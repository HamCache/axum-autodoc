use crate::domain::{
    Document, DocumentConfig, Endpoint, EndpointMeta, Json, Operation, OperationId, Parameter,
    ParameterLocation, Response, ResponseMeta, RoutePath, Tag, component_name,
};
use std::collections::{BTreeMap, BTreeSet, HashSet};

#[derive(Debug, Clone, Default)]
pub struct DocumentService {
    config: DocumentConfig,
}

impl DocumentService {
    pub fn new(config: DocumentConfig) -> Self {
        Self { config }
    }

    #[cfg(test)]
    pub fn assemble(&self, endpoints: Vec<Endpoint>, schemas: BTreeMap<String, Json>) -> Document {
        self.assemble_with_models(endpoints, schemas, &BTreeSet::new())
    }

    pub fn assemble_with_models(
        &self,
        endpoints: Vec<Endpoint>,
        schemas: BTreeMap<String, Json>,
        models: &BTreeSet<String>,
    ) -> Document {
        let mut document = self.empty_document();
        let kept: Vec<Endpoint> = endpoints
            .into_iter()
            .filter(|endpoint| !self.config.exclusion.excludes(endpoint))
            .collect();
        let mut used_tags: Vec<String> = Vec::new();

        let (webhooks, routes): (Vec<Endpoint>, Vec<Endpoint>) = kept
            .into_iter()
            .partition(|endpoint| endpoint.webhook.is_some());
        let mut ids = OperationIds::reserving(&routes);
        let mut named: Vec<(OperationId, Endpoint)> = routes
            .into_iter()
            .map(|endpoint| (ids.assign(&endpoint), endpoint))
            .collect();
        ids.reserve(&webhooks);
        named.extend(
            webhooks
                .into_iter()
                .map(|endpoint| (ids.assign(&endpoint), endpoint)),
        );
        for (id, endpoint) in named {
            let Endpoint {
                method,
                path,
                webhook,
                mut operation,
                meta,
                security_schemes,
                ..
            } = endpoint;
            operation.operation_id = Some(id.as_str().to_string());
            let summary = webhook.as_deref().map_or_else(
                || id.summary(),
                |name| OperationId::from_webhook(name).summary(),
            );
            apply_meta(&mut operation, meta, summary);
            for (name, scheme) in security_schemes {
                document
                    .components
                    .security_schemes
                    .entry(name)
                    .or_insert(scheme);
            }
            for tag in &operation.tags {
                if !used_tags.contains(tag) {
                    used_tags.push(tag.clone());
                }
            }
            if let Some(name) = webhook {
                if operation.responses.is_empty() {
                    operation.add_response(200, Response::empty("OK"));
                }
                document
                    .webhooks
                    .entry(name)
                    .or_insert_with(|| BTreeMap::from([(method, operation)]));
            } else {
                reconcile_path_params(&mut operation, &path);
                document
                    .paths
                    .entry(path.template().to_string())
                    .or_default()
                    .insert(method, operation);
            }
        }

        if !document.components.security_schemes.is_empty() {
            for operation in document
                .paths
                .values_mut()
                .flat_map(|item| item.values_mut())
            {
                operation.mark_public();
            }
        }
        document.components.schemas = reachable_schemas(&document, schemas, models);
        self.add_tags(&mut document, used_tags);
        document
    }

    fn empty_document(&self) -> Document {
        let mut document = Document::new(self.config.info.clone());
        if let Some(version) = &self.config.openapi_version {
            document.openapi.clone_from(version);
        }
        document
            .external_docs
            .clone_from(&self.config.external_docs);
        document.extensions.clone_from(&self.config.extensions);
        document.servers.clone_from(&self.config.servers);
        document.components.security_schemes = self.config.security_schemes.clone();
        document
            .components
            .security_scheme_descriptions
            .clone_from(&self.config.security_scheme_descriptions);
        document
    }

    fn add_tags(&self, document: &mut Document, used: Vec<String>) {
        document.tags.clone_from(&self.config.tags);
        for tag in used {
            if !document.tags.iter().any(|t| t.name == tag) {
                document.tags.push(Tag {
                    name: tag,
                    summary: None,
                    description: None,
                    parent: None,
                    kind: None,
                });
            }
        }
    }
}

fn apply_meta(operation: &mut Operation, meta: EndpointMeta, default_summary: String) {
    let EndpointMeta {
        summary,
        description,
        tags,
        deprecated,
        security,
        responses,
        request_examples,
        ..
    } = meta;
    if summary.is_some() {
        operation.summary = summary;
    }
    if operation.summary.is_none() {
        operation.summary = Some(default_summary);
    }
    if description.is_some() {
        operation.description = description;
    }
    operation.deprecated |= deprecated;
    for tag in &tags {
        operation.add_tag(tag);
    }
    operation.require_one_of(&[security]);
    for declared in responses {
        apply_response(operation, declared);
    }
    for media in operation
        .request_body
        .iter_mut()
        .flat_map(|body| body.content.values_mut())
    {
        media.examples.extend(request_examples.clone());
    }
}

fn apply_response(operation: &mut Operation, declared: ResponseMeta) {
    let ResponseMeta {
        status,
        description,
        summary,
        content,
        headers,
        examples,
    } = declared;
    let response = operation
        .responses
        .entry(status)
        .or_insert_with(|| Response::empty(""));
    if let Some(description) = description {
        response.description = description;
    }
    if summary.is_some() {
        response.summary = summary;
    }
    if !content.is_empty() {
        response.content = content;
    }
    for (name, header) in headers {
        header.insert_into(&mut response.headers, &name);
    }
    for media in response.content.values_mut() {
        media.examples.extend(examples.clone());
    }
}

fn reconcile_path_params(operation: &mut Operation, path: &RoutePath) {
    operation
        .parameters
        .retain(|p| p.location != ParameterLocation::Path || path.params().contains(&p.name));
    for name in path.params() {
        let documented = operation
            .parameters
            .iter()
            .any(|p| p.location == ParameterLocation::Path && &p.name == name);
        if !documented {
            operation.add_parameter(Parameter::path(
                name,
                Json::object([("type", Json::string("string"))]),
            ));
        }
    }
}

fn reachable_schemas(
    document: &Document,
    mut schemas: BTreeMap<String, Json>,
    models: &BTreeSet<String>,
) -> BTreeMap<String, Json> {
    let mut pending: Vec<String> = models.iter().cloned().collect();
    let items = document.paths.values().chain(document.webhooks.values());
    for operation in items.flat_map(|item| item.values()) {
        operation.for_each_schema(|schema| {
            pending.extend(schema.refs().into_iter().filter_map(component_name));
        });
    }
    let mut kept = BTreeMap::new();
    while let Some(name) = pending.pop() {
        if kept.contains_key(&name) {
            continue;
        }
        if let Some(schema) = schemas.remove(&name) {
            pending.extend(schema.refs().into_iter().filter_map(component_name));
            kept.insert(name, schema);
        }
    }
    kept
}

struct OperationIds {
    used: HashSet<OperationId>,
    reserved: HashSet<OperationId>,
}

impl OperationIds {
    fn reserving(endpoints: &[Endpoint]) -> Self {
        let mut ids = Self {
            used: HashSet::new(),
            reserved: HashSet::new(),
        };
        ids.reserve(endpoints);
        ids
    }

    fn reserve(&mut self, endpoints: &[Endpoint]) {
        self.reserved.extend(
            endpoints
                .iter()
                .filter_map(|e| e.meta.operation_id.as_deref().map(OperationId::custom)),
        );
    }

    fn is_free(&self, id: &OperationId, explicit: bool) -> bool {
        !self.used.contains(id) && (explicit || !self.reserved.contains(id))
    }

    fn assign(&mut self, endpoint: &Endpoint) -> OperationId {
        let route = endpoint.webhook.as_deref().map_or_else(
            || OperationId::from_route(endpoint.method, endpoint.path.template()),
            OperationId::from_webhook,
        );
        let explicit = endpoint
            .meta
            .operation_id
            .as_deref()
            .map(OperationId::custom)
            .filter(|id| self.is_free(id, true));
        let derived = endpoint
            .handler
            .as_deref()
            .and_then(OperationId::from_handler)
            .filter(|id| self.is_free(id, false));
        let id = explicit
            .or(derived)
            .or_else(|| Some(route.clone()).filter(|id| self.is_free(id, false)))
            .or_else(|| {
                (2..=self.used.len() + self.reserved.len() + 2)
                    .map(|n| route.with_suffix(n))
                    .find(|id| self.is_free(id, false))
            })
            .unwrap_or(route);
        self.used.insert(id.clone());
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        Exclusion, Info, Method, Operation, PathPattern, Response, RoutePath, SecurityScheme,
    };

    fn endpoint(method: Method, path: &str, handler: &str) -> Endpoint {
        let mut operation = Operation::default();
        operation.add_response(200, Response::empty("OK"));
        let mut e = Endpoint::new(method, RoutePath::parse(path), operation);
        e.handler = Some(handler.to_string());
        e
    }

    #[test]
    fn assembles_paths_info_and_components() {
        let service = DocumentService::new(DocumentConfig {
            info: Info {
                title: "Test".into(),
                ..Info::default()
            },
            ..DocumentConfig::default()
        });
        let object = || Json::object([("type", Json::string("object"))]);
        let reference = |name: &str| {
            Json::object([("$ref", Json::string(format!("#/components/schemas/{name}")))])
        };
        let schemas = BTreeMap::from([
            (
                "User".to_string(),
                Json::object([(
                    "properties",
                    Json::object([("address", reference("Address"))]),
                )]),
            ),
            ("Address".to_string(), object()),
            ("Orphan".to_string(), object()),
        ]);
        let mut list = endpoint(Method::Get, "/users", "app::list");
        list.operation.responses.insert(
            200,
            Response::with_content("OK", "application/json", reference("User")),
        );
        let doc = service.assemble(vec![list], schemas);
        assert_eq!(doc.info.title, "Test");
        let names: Vec<_> = doc.components.schemas.keys().cloned().collect();
        assert_eq!(names, vec!["Address", "User"]);
        let op = &doc.paths["/users"][&Method::Get];
        assert_eq!(op.operation_id.as_deref(), Some("list"));
    }

    #[test]
    fn deduplicates_operation_ids() {
        let doc = DocumentService::default().assemble(
            vec![
                endpoint(Method::Get, "/users", "users::list"),
                endpoint(Method::Get, "/posts", "posts::list"),
                endpoint(Method::Get, "/tags", "tags::list"),
            ],
            BTreeMap::new(),
        );
        let ids: Vec<_> = doc
            .operations()
            .filter_map(|(_, _, op)| op.operation_id.clone())
            .collect();
        assert_eq!(ids.len(), 3);
        assert!(ids.contains(&"list".to_string()));
        assert!(ids.contains(&"getPosts".to_string()) || ids.contains(&"getTags".to_string()));
        let unique: HashSet<_> = ids.iter().collect();
        assert_eq!(unique.len(), 3);
    }

    #[test]
    fn fills_undocumented_path_params_and_drops_unknown_ones() {
        let mut e = endpoint(Method::Get, "/users/{id}/posts/{post}", "app::find");
        e.operation.add_parameter(Parameter::path(
            "id",
            Json::object([("type", Json::string("integer"))]),
        ));
        e.operation
            .add_parameter(Parameter::path("ghost", Json::Null));
        let doc = DocumentService::default().assemble(vec![e], BTreeMap::new());
        let op = &doc.paths["/users/{id}/posts/{post}"][&Method::Get];
        let names: Vec<_> = op.parameters.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["id", "post"]);
    }

    #[test]
    fn applies_meta_and_collects_tags_and_security() {
        let mut e = endpoint(Method::Post, "/users", "app::create");
        e.meta.summary = Some("Create".into());
        e.meta.tags = vec!["Users".into()];
        e.meta.deprecated = true;
        e.operation.require_security("bearerAuth");
        e.security_schemes
            .insert("bearerAuth".into(), SecurityScheme::bearer_jwt());
        let doc = DocumentService::default().assemble(vec![e], BTreeMap::new());
        let op = &doc.paths["/users"][&Method::Post];
        assert_eq!(op.summary.as_deref(), Some("Create"));
        assert!(op.deprecated);
        assert_eq!(doc.tags[0].name, "Users");
        assert!(doc.components.security_schemes.contains_key("bearerAuth"));
    }

    #[test]
    fn marks_operations_without_security_as_public_when_auth_exists() {
        let mut secured = endpoint(Method::Delete, "/users", "app::remove");
        secured.operation.require_security("bearerAuth");
        secured
            .security_schemes
            .insert("bearerAuth".into(), SecurityScheme::bearer_jwt());
        let doc = DocumentService::default().assemble(
            vec![secured, endpoint(Method::Get, "/users", "app::list")],
            BTreeMap::new(),
        );
        assert_eq!(doc.paths["/users"][&Method::Get].security, Some(vec![]));
        assert_eq!(
            doc.paths["/users"][&Method::Delete]
                .security
                .as_ref()
                .map(Vec::len),
            Some(1)
        );
        let open = DocumentService::default()
            .assemble(vec![endpoint(Method::Get, "/a", "app::a")], BTreeMap::new());
        assert_eq!(open.paths["/a"][&Method::Get].security, None);
    }

    #[test]
    fn applies_document_settings_and_response_overrides() {
        let service = DocumentService::new(DocumentConfig {
            openapi_version: Some("3.1.0".into()),
            extensions: BTreeMap::from([("x-logo".to_string(), Json::string("logo.svg"))]),
            ..DocumentConfig::default()
        });
        let mut e = endpoint(Method::Get, "/users", "app::list");
        e.meta.responses = vec![
            ResponseMeta {
                description: Some("All users".into()),
                ..ResponseMeta::new(200)
            },
            ResponseMeta {
                description: Some("Slow down".into()),
                ..ResponseMeta::new(429)
            },
        ];
        let doc = service.assemble(vec![e], BTreeMap::new());
        assert_eq!(doc.openapi, "3.1.0");
        assert_eq!(doc.extensions["x-logo"], Json::string("logo.svg"));
        let op = &doc.paths["/users"][&Method::Get];
        assert_eq!(op.responses[&200].description, "All users");
        assert_eq!(op.responses[&429].description, "Slow down");
    }

    #[test]
    fn fits_the_media_to_the_version() {
        let stream = || {
            let mut e = endpoint(Method::Get, "/events", "app::events");
            e.operation.responses.insert(
                200,
                Response {
                    summary: None,
                    description: "OK".into(),
                    headers: BTreeMap::new(),
                    content: BTreeMap::from([(
                        "text/event-stream".to_string(),
                        crate::domain::MediaType::new(Json::Null).with_item_schema(Json::Null),
                    )]),
                },
            );
            e
        };
        let media = |doc: &Document| {
            let json = serde_json::to_value(doc).unwrap_or_default();
            json["paths"]["/events"]["get"]["responses"]["200"]["content"]["text/event-stream"]
                .clone()
        };
        let current = DocumentService::default().assemble(vec![stream()], BTreeMap::new());
        assert_eq!(current.openapi, "3.2.0");
        assert!(media(&current).get("itemSchema").is_some());
        let older = DocumentService::new(DocumentConfig {
            openapi_version: Some("3.1.0".into()),
            ..DocumentConfig::default()
        })
        .assemble(vec![stream()], BTreeMap::new());
        assert!(media(&older).get("itemSchema").is_none());
        assert!(media(&older).get("x-autodoc-item-schema").is_some());
    }

    #[test]
    fn skips_excluded_and_hidden_endpoints() {
        let service = DocumentService::new(DocumentConfig {
            exclusion: Exclusion {
                paths: vec![PathPattern::parse("/health")],
                ..Exclusion::default()
            },
            ..DocumentConfig::default()
        });
        let mut hidden = endpoint(Method::Get, "/secret", "app::secret");
        hidden.meta.hidden = true;
        let doc = service.assemble(
            vec![
                endpoint(Method::Get, "/health", "app::health"),
                hidden,
                endpoint(Method::Get, "/users", "app::list"),
            ],
            BTreeMap::new(),
        );
        assert_eq!(doc.paths.keys().collect::<Vec<_>>(), vec!["/users"]);
    }
}

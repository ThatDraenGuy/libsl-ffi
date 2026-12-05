use std::{
    collections::HashMap,
    fmt::{Debug, Display},
    hash::Hash,
    sync::{Arc, Mutex},
};

use libsl::{
    ast,
    file::{CanonicalName, FileLoader, LoadedFile},
    AnnotationId, DeclId, ExprId, FileId, LibSl, PredId, StmtId, TyExprId,
};

#[derive(uniffi::Object)]
pub struct FFILibSl {
    inner: Mutex<LibSl>,
}

#[uniffi::export]
impl FFILibSl {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(LibSl::new()),
        }
    }

    pub fn parse_file(
        &self,
        file_name: String,
        contents: String,
    ) -> Result<FileId, libsl::parse::ParseError> {
        let mut inner = self.inner.lock().unwrap();
        inner.parse_file(file_name, &contents)
    }

    pub fn get_file(&self, id: FileId) -> ast::File {
        let inner = self.inner.lock().unwrap();
        inner.file_by_id(id).clone()
    }

    pub fn update_file(&self, id: FileId, value: ast::File) {
        let mut inner = self.inner.lock().unwrap();
        *inner.file_by_id_mut(id) = value
    }

    pub fn get_decl(&self, id: DeclId) -> ast::Decl {
        let inner = self.inner.lock().unwrap();
        inner.decls[id].clone()
    }

    pub fn create_decl(&self, callback: Arc<dyn ForeignDeclCreator>) -> DeclId {
        let mut inner = self.inner.lock().unwrap();
        inner.decls.insert_with_key(|id| callback.create(id))
    }

    pub fn update_decl(&self, id: DeclId, value: ast::Decl) {
        let mut inner = self.inner.lock().unwrap();
        inner.decls[id] = value
    }

    pub fn get_ty_expr(&self, id: TyExprId) -> ast::TyExpr {
        let inner = self.inner.lock().unwrap();
        inner.ty_exprs[id].clone()
    }

    pub fn create_ty_expr(&self, callback: Arc<dyn ForeignTyExprCreator>) -> TyExprId {
        let mut inner = self.inner.lock().unwrap();
        inner.ty_exprs.insert_with_key(|id| callback.create(id))
    }

    pub fn update_ty_expr(&self, id: TyExprId, value: ast::TyExpr) {
        let mut inner = self.inner.lock().unwrap();
        inner.ty_exprs[id] = value
    }

    pub fn get_expr(&self, id: ExprId) -> ast::Expr {
        let inner = self.inner.lock().unwrap();
        inner.exprs[id].clone()
    }

    pub fn create_expr(&self, callback: Arc<dyn ForeignExprCreator>) -> ExprId {
        let mut inner = self.inner.lock().unwrap();
        inner.exprs.insert_with_key(|id| callback.create(id))
    }

    pub fn update_expr(&self, id: ExprId, value: ast::Expr) {
        let mut inner = self.inner.lock().unwrap();
        inner.exprs[id] = value
    }

    pub fn get_stmt(&self, id: StmtId) -> ast::Stmt {
        let inner = self.inner.lock().unwrap();
        inner.stmts[id].clone()
    }

    pub fn create_stmt(&self, callback: Arc<dyn ForeignStmtCreator>) -> StmtId {
        let mut inner = self.inner.lock().unwrap();
        inner.stmts.insert_with_key(|id| callback.create(id))
    }

    pub fn update_stmt(&self, id: StmtId, value: ast::Stmt) {
        let mut inner = self.inner.lock().unwrap();
        inner.stmts[id] = value
    }

    pub fn get_pred(&self, id: PredId) -> ast::Pred {
        let inner = self.inner.lock().unwrap();
        inner.preds[id].clone()
    }

    pub fn create_pred(&self, callback: Arc<dyn ForeignPredCreator>) -> PredId {
        let mut inner = self.inner.lock().unwrap();
        inner.preds.insert_with_key(|id| callback.create(id))
    }

    pub fn update_pred(&self, id: PredId, value: ast::Pred) {
        let mut inner = self.inner.lock().unwrap();
        inner.preds[id] = value
    }

    pub fn get_annotation(&self, id: AnnotationId) -> ast::Annotation {
        let inner = self.inner.lock().unwrap();
        inner.annotations[id].clone()
    }

    pub fn create_annotation(&self, callback: Arc<dyn ForeignAnnotationCreator>) -> AnnotationId {
        let mut inner = self.inner.lock().unwrap();
        inner.annotations.insert_with_key(|id| callback.create(id))
    }

    pub fn update_annotation(&self, id: AnnotationId, value: ast::Annotation) {
        let mut inner = self.inner.lock().unwrap();
        inner.annotations[id] = value
    }
}

#[uniffi::export(with_foreign)]
pub trait ForeignAnnotationCreator: Send + Sync {
    fn create(&self, id: AnnotationId) -> ast::Annotation;
}

#[uniffi::export(with_foreign)]
pub trait ForeignDeclCreator: Send + Sync {
    fn create(&self, id: DeclId) -> ast::Decl;
}

#[uniffi::export(with_foreign)]
pub trait ForeignExprCreator: Send + Sync {
    fn create(&self, id: ExprId) -> ast::Expr;
}

#[uniffi::export(with_foreign)]
pub trait ForeignStmtCreator: Send + Sync {
    fn create(&self, id: StmtId) -> ast::Stmt;
}

#[uniffi::export(with_foreign)]
pub trait ForeignPredCreator: Send + Sync {
    fn create(&self, id: PredId) -> ast::Pred;
}

#[uniffi::export(with_foreign)]
pub trait ForeignTyExprCreator: Send + Sync {
    fn create(&self, id: TyExprId) -> ast::TyExpr;
}

/// Интерфейс для имплементации во внешнем языке
#[uniffi::export(with_foreign)]
pub trait ForeignFileLoader: Send + Sync {
    fn resolve_canonical_name(&self, path: String) -> Arc<dyn ForeignCanonicalName>;
    fn load(&self, path: Arc<dyn ForeignCanonicalName>) -> String;
}

/// Адаптер внешнего интерфейса [`ForeignFileLoader`]
#[derive(uniffi::Object)]
pub struct FFIFileLoader {
    inner: Arc<dyn ForeignFileLoader>,
    resolved_names: HashMap<String, FFICanonicalName>,
    loaded_files: HashMap<FFICanonicalName, String>,
}

#[uniffi::export]
impl FFIFileLoader {
    #[uniffi::constructor]
    pub fn new(inner: Arc<dyn ForeignFileLoader>) -> Self {
        Self {
            inner,
            resolved_names: HashMap::new(),
            loaded_files: HashMap::new(),
        }
    }
}

impl FileLoader for FFIFileLoader {
    type CanonicalName = FFICanonicalName;

    type Error = String;

    fn load<'a>(
        &'a mut self,
        path: &str,
    ) -> Result<libsl::file::LoadedFile<'a, Self::CanonicalName>, Self::Error> {
        let canonical_name = self
            .resolved_names
            .entry(path.to_owned())
            .or_insert_with(|| {
                let name = self.inner.resolve_canonical_name(path.to_owned());
                FFICanonicalName { inner: name }
            })
            .clone();

        if self.loaded_files.contains_key(&canonical_name) {
            let contents = self.loaded_files.get(&canonical_name).unwrap();
            return Ok(LoadedFile {
                canonical_name,
                contents,
            });
        }
        let res = self.inner.load(canonical_name.clone().inner);
        self.loaded_files.insert(canonical_name.clone(), res);
        let contents = self.loaded_files.get(&canonical_name).unwrap();

        Ok(LoadedFile {
            canonical_name,
            contents,
        })
    }

    fn get<'a>(&'a self, name: &Self::CanonicalName) -> &'a str {
        self.loaded_files.get(name).unwrap()
    }
}

#[uniffi::export(with_foreign)]
pub trait ForeignCanonicalName: Send + Sync {
    fn as_debug_string(&self) -> String;
    fn to_bytes(&self) -> Vec<u8>;
    fn equal(&self, other: Arc<dyn ForeignCanonicalName>) -> bool;
    fn clone(&self) -> Arc<dyn ForeignCanonicalName>;
}

pub struct FFICanonicalName {
    inner: Arc<dyn ForeignCanonicalName>,
}

impl CanonicalName for FFICanonicalName {}
impl Debug for FFICanonicalName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.inner.as_debug_string())
    }
}
impl Display for FFICanonicalName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.inner.as_debug_string())
    }
}
impl Hash for FFICanonicalName {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write(&self.inner.to_bytes())
    }
}
impl PartialEq for FFICanonicalName {
    fn eq(&self, other: &Self) -> bool {
        self.inner.equal(other.inner.clone())
    }
}
impl Eq for FFICanonicalName {}
impl Clone for FFICanonicalName {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

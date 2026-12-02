use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct PermissionDef {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
}

pub const ROLES: &[&str] = &["RECEPCION", "CAJERO", "REPORTES", "ADMIN"];

pub const PERMISSIONS: &[PermissionDef] = &[
    PermissionDef { key: "dashboard.view", label: "Ver dashboard de ventas del dia", group: "Dashboard" },
    PermissionDef { key: "passes.view", label: "Ver pases", group: "Pases" },
    PermissionDef { key: "passes.create", label: "Emitir pases", group: "Pases" },
    PermissionDef { key: "passes.edit", label: "Editar datos originales del pase", group: "Pases" },
    PermissionDef { key: "passes.cancel", label: "Anular pases", group: "Pases" },
    PermissionDef { key: "passes.reprint", label: "Reimprimir pases", group: "Pases" },
    PermissionDef { key: "cashier.view", label: "Ver el modulo de caja", group: "Caja" },
    PermissionDef { key: "cashier.liquidate", label: "Registrar consumo y liquidar", group: "Caja" },
    PermissionDef { key: "reports.view", label: "Ver reportes", group: "Reportes" },
    PermissionDef { key: "reports.export", label: "Exportar reportes a Excel", group: "Reportes" },
    PermissionDef { key: "reports.verify", label: "Verificar pases (check en reportes)", group: "Reportes" },
    PermissionDef { key: "catalogs.view", label: "Ver catalogos del negocio", group: "Catalogos" },
    PermissionDef { key: "catalogs.manage", label: "Administrar catalogos y tarifas", group: "Catalogos" },
    PermissionDef { key: "settings.view", label: "Ver configuracion", group: "Sistema" },
    PermissionDef { key: "settings.manage", label: "Modificar configuracion", group: "Sistema" },
    PermissionDef { key: "database.manage", label: "Gestionar la base de datos", group: "Sistema" },
    PermissionDef { key: "users.view", label: "Ver usuarios", group: "Sistema" },
    PermissionDef { key: "users.manage", label: "Administrar usuarios", group: "Sistema" },
    PermissionDef { key: "permissions.manage", label: "Editar la matriz de permisos", group: "Sistema" },
    PermissionDef { key: "terminals.view", label: "Ver terminales autorizadas", group: "Sistema" },
    PermissionDef { key: "terminals.manage", label: "Autorizar y bloquear terminales", group: "Sistema" },
];

pub fn permission_exists(key: &str) -> bool {
    PERMISSIONS.iter().any(|p| p.key == key)
}

pub fn role_exists(role: &str) -> bool {
    ROLES.contains(&role)
}

/// Matriz inicial. ADMIN siempre conserva todos los permisos.
pub fn default_allowed(role: &str, permission: &str) -> bool {
    match role {
        "ADMIN" => true,
        "RECEPCION" => matches!(
            permission,
            "dashboard.view"
                | "passes.view"
                | "passes.create"
                | "passes.reprint"
                | "passes.cancel"
                | "catalogs.view"
        ),
        "CAJERO" => matches!(
            permission,
            "dashboard.view"
                | "passes.view"
                | "passes.reprint"
                | "cashier.view"
                | "cashier.liquidate"
                | "reports.view"
                | "catalogs.view"
        ),
        "REPORTES" => matches!(
            permission,
            "dashboard.view"
                | "passes.view"
                | "cashier.view"
                | "reports.view"
                | "reports.export"
                | "reports.verify"
                | "catalogs.view"
        ),
        _ => false,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RolePermission {
    pub role: String,
    pub permission: String,
    pub allowed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PermissionMatrix {
    pub roles: Vec<String>,
    pub permissions: Vec<PermissionDef>,
    pub matrix: Vec<RolePermission>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PermissionUpdate {
    pub role: String,
    pub permission: String,
    pub allowed: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PermissionUpdateInput {
    pub updates: Vec<PermissionUpdate>,
}

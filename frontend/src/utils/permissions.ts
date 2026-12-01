export function hasPermission(permissions: string[], key: string): boolean {
  return permissions.includes(key);
}

export function hasAnyPermission(permissions: string[], keys: string[]): boolean {
  return keys.some((key) => permissions.includes(key));
}

export function isAdmin(role: string | undefined): boolean {
  return role === 'ADMIN';
}

export function capitalized(value: string): string {
  return value.charAt(0).toUpperCase() + value.slice(1).toLowerCase();
}

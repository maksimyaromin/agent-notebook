export type Endpoint = { id: string; url: string; secret: string; enabled: boolean };

const endpoints = new Map<string, Endpoint>();

export function register(endpoint: Endpoint): void {
  endpoints.set(endpoint.id, endpoint);
}

export function disable(id: string): void {
  const endpoint = endpoints.get(id);
  if (endpoint) endpoint.enabled = false;
}

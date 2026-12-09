import { sign } from "./sign.ts";
import { next, type Next } from "./retry.ts";

export type Delivery = { id: string; event: string; url: string; secret: string; body: string; attempt: number };

export async function send(delivery: Delivery, now: Date): Promise<Next> {
  const headers = {
    "content-type": "application/json",
    "webhook-id": delivery.id,
    "webhook-event": delivery.event,
    "webhook-signature": sign(delivery.secret, delivery.body),
  };
  let status: number | null = null;
  try {
    const response = await fetch(delivery.url, { method: "POST", headers, body: delivery.body, signal: AbortSignal.timeout(10_000) });
    status = response.status;
  } catch {
    status = null;
  }
  return next(status, delivery.attempt, now);
}

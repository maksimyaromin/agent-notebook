const orders = new Map();

export function createOrder(id, items, shippingCents) {
  const itemsCents = items.reduce((sum, item) => sum + item.priceCents, 0);
  const order = { id, items, itemsCents, shippingCents, status: "open" };
  orders.set(id, order);
  return order;
}

export function getOrder(id) {
  return orders.get(id);
}

export function markPaid(id) {
  const order = orders.get(id);
  order.status = "paid";
  return order;
}

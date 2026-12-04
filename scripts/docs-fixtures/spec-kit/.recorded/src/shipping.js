export function shippingCents(totalCents) {
  return totalCents >= 5000 ? 0 : 499;
}

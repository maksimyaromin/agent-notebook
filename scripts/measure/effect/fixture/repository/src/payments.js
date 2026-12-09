export function chargeCard(order, card, gateway) {
  const answer = gateway.charge(card.token, order.itemsCents + order.shippingCents);
  if (!answer.ok) {
    return { paid: false, reason: answer.reason };
  }
  return { paid: true, chargeId: answer.id };
}

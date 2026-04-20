use crate::domain::shopping_cart::enterprise::entities::cart::Cart;
use serde::Serialize;

#[derive(Serialize)]
pub struct CartItemViewModel {
    pub id: String,
    pub sku_id: String,
    pub quantity: u32,
    pub unit_price_cents: i64,
    pub total_price_cents: i64,
}

#[derive(Serialize)]
pub struct CartViewModel {
    pub id: String,
    pub user_id: Option<String>,
    pub status: String,
    pub items: Vec<CartItemViewModel>,
    pub total_cents: i64,
}

pub struct CartPresenter;

impl CartPresenter {
    pub fn to_http(cart: Cart) -> CartViewModel {
        let items: Vec<CartItemViewModel> = cart
            .props()
            .items
            .iter()
            .map(|item| CartItemViewModel {
                id: item.id().value().to_string(),
                sku_id: item.props().sku_id.value().to_string(),
                quantity: item.props().quantity,
                unit_price_cents: item.props().unit_price_cents,
                total_price_cents: item.props().unit_price_cents * (item.props().quantity as i64),
            })
            .collect();

        let total_cents = items.iter().map(|i| i.total_price_cents).sum();

        CartViewModel {
            id: cart.id().value().to_string(),
            user_id: cart
                .props()
                .user_id
                .as_ref()
                .map(|id| id.value().to_string()),
            status: format!("{:?}", cart.props().status),
            items,
            total_cents,
        }
    }
}

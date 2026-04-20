use crate::core::errors::{AppError, AppResult};
use crate::core::unique_entity_id::UniqueEntityId;
use crate::domain::shopping_cart::application::repositories::cart_repository::CartRepository;
use crate::domain::shopping_cart::application::repositories::product_repository::ProductRepository;
use crate::domain::shopping_cart::enterprise::entities::cart::{Cart, CartProps, CartStatus};
use crate::domain::shopping_cart::enterprise::entities::cart_item::{CartItem, CartItemProps};
use chrono::Utc;

pub struct CartService<C, P>
where
    C: CartRepository,
    P: ProductRepository,
{
    cart_repo: C,
    product_repo: P,
}

impl<C, P> CartService<C, P>
where
    C: CartRepository,
    P: ProductRepository,
{
    pub fn new(cart_repo: C, product_repo: P) -> Self {
        Self {
            cart_repo,
            product_repo,
        }
    }

    /// Adiciona um produto ao carrinho, tratando a criação do carrinho e incremento de itens.
    pub async fn add_product_to_cart(
        &self,
        cart_id: Option<UniqueEntityId>,
        user_id: Option<UniqueEntityId>,
        sku_id: UniqueEntityId,
        quantity: u32,
    ) -> AppResult<Cart> {
        // 1. Validar existência do Produto/SKU
        let product = self
            .product_repo
            .find_by_sku(sku_id.clone())
            .await?
            .ok_or_else(|| AppError::NotFound)?;

        // 2. Obter ou iniciar novo Carrinho
        let mut cart = match cart_id {
            Some(id) => self
                .cart_repo
                .get(id)
                .await?
                .ok_or_else(|| AppError::NotFound)?,
            None => self.create_new_cart(user_id),
        };

        // 3. Lógica de atualização ou inserção
        // Buscamos o preço atual (num cenário real viria de uma tabela de preços ou SKU)
        let current_price = 15000; // Exemplo: R$ 150,00

        self.update_cart_logic(
            &mut cart,
            sku_id,
            product.id().clone(),
            quantity,
            current_price,
        );

        // 4. Persistência Atômica (O save do repositório cuida do Cart + Itens)
        self.cart_repo.save(cart.clone()).await?;

        Ok(cart)
    }

    fn create_new_cart(&self, user_id: Option<UniqueEntityId>) -> Cart {
        Cart::create(
            CartProps {
                user_id,
                status: CartStatus::Active,
                currency: "BRL".to_string(),
                items: vec![],
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            None,
        )
    }

    fn update_cart_logic(
        &self,
        cart: &mut Cart,
        sku_id: UniqueEntityId,
        product_id: UniqueEntityId,
        quantity: u32,
        price: i64,
    ) {
        let mut props = cart.props().clone();

        // Verifica se o SKU já está no carrinho
        let existing_item_idx = props.items.iter().position(|i| i.props().sku_id == sku_id);

        if let Some(idx) = existing_item_idx {
            // Se já existe, atualizamos a quantidade na mão (ou via método da entidade)
            let mut item_props = props.items[idx].props().clone();
            item_props.quantity += quantity;
            item_props.updated_at = Utc::now();

            props.items[idx] = CartItem::create(item_props, Some(props.items[idx].id().clone()));
        } else {
            // Se não existe, cria um novo item
            let new_item = CartItem::create(
                CartItemProps {
                    sku_id,
                    product_id,
                    quantity,
                    unit_price_cents: price,
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                },
                None,
            );
            props.items.push(new_item);
        }

        props.updated_at = Utc::now();
        // Nota: Se sua Entity<Props> for imutável, você precisará de um método
        // no Cart para atualizar as props internas.
    }
}

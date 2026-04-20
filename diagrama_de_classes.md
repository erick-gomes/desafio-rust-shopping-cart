classDiagram
    class Cart {
        +Uuid id
        +Uuid user_id?
        +CartStatus status
        +String currency
        +Vec<CartItem> items
        +DateTime created_at
        +DateTime updated_at
        +calculate_total() i64
    }

    class CartItem {
        +Uuid sku_id //chave composta
        +Uuid product_id //chave composta
        +u32 quantity
        +i64 unit_price_cents
        +DateTime created_at
        +DateTime updated_at
        +subtotal() i64
    }

    class Sku {
        +Uuid id
        +Uuid product_id
        +String sku_code
        +String color
        +String size
        +i32 stock_quantity
    }

    class Product {
        +Uuid id
        +String name
        +String description
        +String category
    }

    class CartStatus {
        <<enumeration>>
        Active
        Abandoned
        Converted
        Merged
    }

    Cart "1" *-- "0..*" CartItem : contém
    CartItem "n" --> "1" Sku : referencia (variante)
    Sku "n" --> "1" Product : pertence a
    Cart ..> CartStatus : estado
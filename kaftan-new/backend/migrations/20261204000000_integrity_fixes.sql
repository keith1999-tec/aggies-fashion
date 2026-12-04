-- Keep order history intact: deleting a product used to silently delete the
-- order lines that referenced it (ON DELETE CASCADE). Block that instead.
ALTER TABLE order_items DROP CONSTRAINT order_items_product_id_fkey;
ALTER TABLE order_items
    ADD CONSTRAINT order_items_product_id_fkey
    FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT;

-- Every order line must belong to an order.
ALTER TABLE order_items ALTER COLUMN order_id SET NOT NULL;

-- Orders must belong to a real user.
ALTER TABLE orders
    ADD CONSTRAINT orders_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id);

-- Last line of defence against overselling.
ALTER TABLE products ADD CONSTRAINT in_stock_non_negative CHECK (in_stock >= 0);

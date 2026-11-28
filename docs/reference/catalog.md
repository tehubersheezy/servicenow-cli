<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn catalog

Service Catalog operations (catalogs, items, cart, ordering).

**Commands**

- [`sn catalog list`](#sn-catalog-list): List service catalogs.
- [`sn catalog get`](#sn-catalog-get): Get a specific catalog.
- [`sn catalog categories`](#sn-catalog-categories): List categories for a catalog.
- [`sn catalog category`](#sn-catalog-category): Get a specific category.
- [`sn catalog items`](#sn-catalog-items): List catalog items.
- [`sn catalog item`](#sn-catalog-item): Get a specific catalog item.
- [`sn catalog item-variables`](#sn-catalog-item-variables): Get variables for a catalog item.
- [`sn catalog order`](#sn-catalog-order): Order a catalog item immediately.
- [`sn catalog add-to-cart`](#sn-catalog-add-to-cart): Add a catalog item to cart.
- [`sn catalog cart`](#sn-catalog-cart): Get the current cart.
- [`sn catalog cart-update`](#sn-catalog-cart-update): Update a cart item.
- [`sn catalog cart-remove`](#sn-catalog-cart-remove): Remove an item from cart.
- [`sn catalog cart-empty`](#sn-catalog-cart-empty): Empty the cart.
- [`sn catalog checkout`](#sn-catalog-checkout): Check out the cart.
- [`sn catalog submit-order`](#sn-catalog-submit-order): Submit the cart order.
- [`sn catalog wishlist`](#sn-catalog-wishlist): Get the wishlist.

## sn catalog list

List service catalogs.

```text
sn catalog list [--text TEXT] [GLOBAL_FLAG ...]
```

**Flags**

- `--text TEXT`: Search text for catalogs. Also spelled `--sysparm-text`.

## sn catalog get

Get a specific catalog.

```text
sn catalog get SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the catalog.

## sn catalog categories

List categories for a catalog.

```text
sn catalog categories CATALOG_SYS_ID [--setlimit SETLIMIT] [--offset OFFSET] \
    [--top-level-only] [GLOBAL_FLAG ...]
```

**Arguments**

- `CATALOG_SYS_ID`: Catalog sys_id.

**Flags**

- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `100`.
- `--offset OFFSET`: Starting offset for manual pagination. Also spelled `--sysparm-offset`.
- `--top-level-only`: Show only top-level categories. Also spelled `--sysparm-top-level-only`.

## sn catalog category

Get a specific category.

```text
sn catalog category SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the category.

## sn catalog items

List catalog items.

```text
sn catalog items [--text TEXT] [--category CATEGORY] [--catalog CATALOG] \
    [--item-type ITEM_TYPE] [--setlimit SETLIMIT] [--offset OFFSET] \
    [GLOBAL_FLAG ...]
```

**Flags**

- `--text TEXT`: Search text for items. Also spelled `--sysparm-text`.
- `--category CATEGORY`: Filter by category sys_id. Also spelled `--sysparm-category`.
- `--catalog CATALOG`: Filter by catalog sys_id. Also spelled `--sysparm-catalog`.
- `--item-type ITEM_TYPE`: Filter by type (e.g. `record_producer`). Also spelled `--sysparm-type`.
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `100`.
- `--offset OFFSET`: Starting offset for manual pagination. Also spelled `--sysparm-offset`.

## sn catalog item

Get a specific catalog item.

```text
sn catalog item SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the catalog item.

## sn catalog item-variables

Get variables for a catalog item.

```text
sn catalog item-variables SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the catalog item.

## sn catalog order

Order a catalog item immediately.

```text
sn catalog order SYS_ID [--data DATA | --field FIELD ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the catalog item.

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn catalog add-to-cart

Add a catalog item to cart.

```text
sn catalog add-to-cart SYS_ID [--data DATA | --field FIELD ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the catalog item.

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn catalog cart

Get the current cart.

```text
sn catalog cart [GLOBAL_FLAG ...]
```

## sn catalog cart-update

Update a cart item.

```text
sn catalog cart-update CART_ITEM_ID [--data DATA | --field FIELD ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `CART_ITEM_ID`: sys_id of the cart item.

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn catalog cart-remove

Remove an item from cart.

```text
sn catalog cart-remove CART_ITEM_ID [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `CART_ITEM_ID`: sys_id of the cart item.

**Flags**

- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).

## sn catalog cart-empty

Empty the cart.

```text
sn catalog cart-empty SYS_ID [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: Cart sys_id.

**Flags**

- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).

## sn catalog checkout

Check out the cart.

```text
sn catalog checkout [GLOBAL_FLAG ...]
```

## sn catalog submit-order

Submit the cart order.

```text
sn catalog submit-order [GLOBAL_FLAG ...]
```

## sn catalog wishlist

Get the wishlist.

```text
sn catalog wishlist [GLOBAL_FLAG ...]
```

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).

# Getting started with Central

A short guide for people using Central. More sections follow, starting with Up (parent item) and Across (related item) ([#226](https://github.com/PoweredUpLabs/Central/issues/226)).

## Types vs properties: a rule of thumb

Central describes things with **types** (what kind of thing it is) and **properties** (facts about it). Use these rules to pick one.

- **If a kind of thing needs its own fields or behavior, make it a type.** A Book and a Movie have different fields, so they are two types.
- **If it is only a label for sorting and filtering, make it a select property** named for the question it answers: **Role** for a person, **List** for an item, **Category** for a project. Use **multi-select** when something can be more than one: one item can be on both the Grocery list and the Wish list.
- **Give each question its own property,** so no single field gets overloaded.
- **If an answer needs its own details, make it a type and link to it instead.** A role with a description or members is a type, not a select option.
- **Keep Tags for loose, freeform labels only.**
- **Avoid a property named "Kind".** It is easy to mix up with Type.

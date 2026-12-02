// C# 15 union: a value is exactly one of a fixed set of types
public sealed record Product(int Id, string Name);
public sealed record ProductNotFound(int Id);
public union ProductLookup(Product, ProductNotFound);

ProductLookup result = new Product(42, "Mechanical keyboard");

// The compiler checks that every case is handled
string message = result switch
{
    Product product => $"Found {product.Name}",
    ProductNotFound missing => $"No product with ID {missing.Id}",
};
Console.WriteLine(message);
// Before C# 15: OneOf libraries, or base classes plus a default arm.

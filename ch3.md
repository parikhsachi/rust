# Chapter 3: Variables and Mutability
- Variables immutable by default, can become mutable if you use the mut prefix infront of it
- If you try to change the value, the virtualized component does not hold mutable memory that can grow (ie alloting a larger buffer), and is static, so if you don't prefix w mut, then if you try to alter the var later on it will error. This allows programmers to use flexible memory in a way that isn't as complex as C, but is as secure (using natural language/abstraction w max flexibility)
- This is a security first way to allow for freedom to create something complex in a safe way, hack proof by virtue of design (implementing best practices inside the grammar, but not as strict as C where everything is declared outright)
- Const values (capital is pref grammar) are immutable always (cannot be injected with a mut prefix by hackers), can only be set to a constant expression, whereas non-mutable vars can be set to a value that is generated at compile time (useful for graphics/physics/math with complex expr)
- ex: const TIME: u32 = 60 * 60 *3;
- Can declare a new var with the same name that can reference its previous memory to generate a new value, or mutate its value outright, ie let mut x = 6; x =7; x = x*x -> compile time (reads right to left via pemdas) to bind this value to the name of the memory, like the left hand side is the name/abstraction, and the right hand side is the memory/value
- Constants are valid within the scope declared, helps maintain code + you only have to change the val once for it's reference to change throughout (ie const file used for a graphics library/rgb definitions, language->assembly->binary)

# Shadowing
- Essentially when you declare a new variable memory without changing the name/address of where the memory is stored (a mut variable), the compiler compiles top down, so if 0x1 is set to 5 and then later its multiplied and still referencing the same name/memory, the compiler uses the value of 0x1 is 25. If this name is referenced throughout the code, the value it takes on is the one that comes after it (it shadows it)
- Constants are primitives,  

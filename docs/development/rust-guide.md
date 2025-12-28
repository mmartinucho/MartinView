# Guia Rust para Iniciantes

> **Para desenvolvedores vindos de JavaScript/TypeScript/Python**

## 🦀 Por que Rust?

- **Performance**: Tão rápido quanto C/C++
- **Memory Safety**: Sem garbage collector, sem data races
- **Type Safety**: Sistema de tipos poderoso
- **Concurrency**: Async/await nativo e seguro
- **WASM**: Compile para web sem esforço

---

## 📚 Conceitos Básicos

### Ownership (Propriedade)

Rust's killer feature. Cada valor tem um único "dono".

```rust
// JavaScript
let a = [1, 2, 3];
let b = a;  // b é uma cópia da referência
a.push(4);  // OK

// Rust
let a = vec![1, 2, 3];
let b = a;  // a foi "movido" para b
// a.push(4);  // ❌ ERRO: a não existe mais!
```

**Solução 1: Clone**
```rust
let a = vec![1, 2, 3];
let b = a.clone();  // Clone explícito
a.push(4);  // ✅ OK agora
```

**Solução 2: Borrowing (Empréstimo)**
```rust
let a = vec![1, 2, 3];
let b = &a;  // b "empresta" a (imutável)
println!("{:?}", b);  // Usa b
// a ainda é válido aqui
```

### Borrowing & References

```rust
// Empréstimo imutável (&T)
fn print_vec(v: &Vec<i32>) {
    println!("{:?}", v);
}

let nums = vec![1, 2, 3];
print_vec(&nums);  // Empresta
print_vec(&nums);  // Pode emprestar várias vezes
// nums ainda é válido

// Empréstimo mutável (&mut T)
fn add_one(v: &mut Vec<i32>) {
    v.push(1);
}

let mut nums = vec![1, 2, 3];
add_one(&mut nums);  // Empresta mutavelmente
// Só pode ter UM empréstimo mutável por vez!
```

**Regras de Borrowing:**
1. Múltiplos `&T` (imutáveis) OU um único `&mut T` (mutável)
2. Referências devem ser válidas durante seu uso

### Lifetimes (Tempos de Vida)

Dizem ao compilador quanto tempo uma referência é válida.

```rust
// Sem lifetime (compilador infere)
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap()
}

// Com lifetime explícito
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
// 'a significa: "a referência retornada vive tanto quanto x e y"
```

Na maioria dos casos, não precisa se preocupar com isso!

---

## 🔧 Tipos Comuns

### Option<T> (equivalente a null/undefined)

```rust
// JavaScript
function getUserAge(user) {
    return user?.age;  // pode ser undefined
}

// Rust
fn get_user_age(user: Option<User>) -> Option<u32> {
    user.map(|u| u.age)
}

// Pattern matching
match user {
    Some(u) => println!("Age: {}", u.age),
    None => println!("No user"),
}

// Ou if let
if let Some(u) = user {
    println!("Age: {}", u.age);
}

// Ou unwrap (panic se None)
let age = user.unwrap().age;  // ⚠️ Perigoso!

// Ou unwrap_or (valor default)
let age = user.unwrap_or(User::default()).age;
```

### Result<T, E> (para erros)

```rust
// JavaScript
async function fetchUser(id) {
    try {
        const res = await fetch(`/api/user/${id}`);
        return await res.json();
    } catch (err) {
        console.error(err);
        return null;
    }
}

// Rust
async fn fetch_user(id: u32) -> Result<User, Error> {
    let res = reqwest::get(&format!("/api/user/{}", id)).await?;
    let user = res.json::<User>().await?;
    Ok(user)
}
// O '?' propaga o erro automaticamente!

// Usando
match fetch_user(123).await {
    Ok(user) => println!("User: {:?}", user),
    Err(e) => eprintln!("Error: {}", e),
}
```

---

## 🏗️ Structs & Enums

### Structs (similar a classes/objetos)

```rust
// JavaScript/TypeScript
class User {
    constructor(name, age) {
        this.name = name;
        this.age = age;
    }
    
    greet() {
        console.log(`Hi, I'm ${this.name}`);
    }
}

// Rust
struct User {
    name: String,
    age: u32,
}

impl User {
    // Constructor associado
    fn new(name: String, age: u32) -> Self {
        User { name, age }
    }
    
    // Método (recebe &self)
    fn greet(&self) {
        println!("Hi, I'm {}", self.name);
    }
    
    // Método mutável
    fn have_birthday(&mut self) {
        self.age += 1;
    }
}

// Uso
let mut user = User::new("Mike".to_string(), 30);
user.greet();
user.have_birthday();
```

### Enums (muito mais poderosos que TS)

```rust
// TypeScript
type Status = "loading" | "success" | "error";

// Rust - enums podem ter dados!
enum Status {
    Loading,
    Success(User),
    Error(String),
}

// Pattern matching
match status {
    Status::Loading => println!("Loading..."),
    Status::Success(user) => println!("User: {:?}", user),
    Status::Error(msg) => eprintln!("Error: {}", msg),
}
```

---

## ⚡ Async/Await

```rust
// JavaScript
async function loadData() {
    const user = await fetchUser();
    const posts = await fetchPosts(user.id);
    return { user, posts };
}

// Rust (com tokio)
async fn load_data() -> Result<Data, Error> {
    let user = fetch_user().await?;
    let posts = fetch_posts(user.id).await?;
    Ok(Data { user, posts })
}

// Runtime tokio
#[tokio::main]
async fn main() {
    let data = load_data().await;
}
```

**Tokio** é o runtime async mais usado (como Node.js event loop).

---

## 📦 Traits (similar a interfaces)

```rust
// TypeScript
interface Drawable {
    draw(): void;
}

class Circle implements Drawable {
    draw() { /* ... */ }
}

// Rust
trait Drawable {
    fn draw(&self);
}

struct Circle {
    radius: f64,
}

impl Drawable for Circle {
    fn draw(&self) {
        println!("Drawing circle with radius {}", self.radius);
    }
}

// Traits podem ter métodos default
trait Logger {
    fn log(&self, msg: &str) {
        println!("[LOG] {}", msg);
    }
}
```

---

## 🎯 Padrões Úteis no MartinView

### 1. Builder Pattern

```rust
// Melhor que construtores com muitos parâmetros
struct AddonConfig {
    name: String,
    version: String,
    timeout: u64,
}

impl AddonConfig {
    fn builder() -> AddonConfigBuilder {
        AddonConfigBuilder::default()
    }
}

struct AddonConfigBuilder {
    name: Option<String>,
    version: Option<String>,
    timeout: Option<u64>,
}

impl AddonConfigBuilder {
    fn name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }
    
    fn version(mut self, version: String) -> Self {
        self.version = Some(version);
        self
    }
    
    fn build(self) -> AddonConfig {
        AddonConfig {
            name: self.name.unwrap_or_default(),
            version: self.version.unwrap_or_default(),
            timeout: self.timeout.unwrap_or(30),
        }
    }
}

// Uso
let config = AddonConfig::builder()
    .name("Local Media".into())
    .version("1.0.0".into())
    .build();
```

### 2. Error Handling com thiserror

```rust
use thiserror::Error;

#[derive(Error, Debug)]
enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    
    #[error("File not found: {path}")]
    FileNotFound { path: String },
}

// Uso
fn load_file(path: &str) -> Result<String, AppError> {
    std::fs::read_to_string(path)
        .map_err(|_| AppError::FileNotFound { 
            path: path.to_string() 
        })
}
```

### 3. Serde para JSON

```rust
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
struct User {
    id: u32,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
}

// Para JSON
let user = User { id: 1, name: "Mike".into(), email: None };
let json = serde_json::to_string(&user)?;

// De JSON
let user: User = serde_json::from_str(&json)?;
```

---

## 🧪 Testing

```rust
// Testes no mesmo arquivo
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_user_creation() {
        let user = User::new("Mike".into(), 30);
        assert_eq!(user.name, "Mike");
        assert_eq!(user.age, 30);
    }
    
    #[tokio::test]
    async fn test_async_function() {
        let result = fetch_user(123).await;
        assert!(result.is_ok());
    }
}

// Rodar: cargo test
```

---

## 📚 Recursos para Aprender

### Livros (Gratuitos)
- [The Rust Book](https://doc.rust-lang.org/book/) - Oficial e excelente
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Aprenda com exemplos
- [Async Book](https://rust-lang.github.io/async-book/) - Para async/await

### Ferramentas
- [Rust Playground](https://play.rust-lang.org/) - Teste código online
- [Docs.rs](https://docs.rs/) - Documentação de todas as crates
- [Crates.io](https://crates.io/) - Repositório de bibliotecas

### Dicas
1. **Lute com o compilador no começo** - Depois você agradece!
2. **Use `clippy`** - Linter que ensina boas práticas
3. **Leia mensagens de erro** - São muito úteis
4. **Comece pequeno** - Faça CLIs simples antes de web apps

---

## 🎓 Exercícios Práticos

### 1. Criar um scanner de arquivos

```rust
use std::fs;
use std::path::Path;

fn scan_directory(path: &Path) -> Result<Vec<String>, std::io::Error> {
    let mut files = Vec::new();
    
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_file() {
            if let Some(ext) = path.extension() {
                if ext == "mp4" || ext == "mkv" {
                    files.push(path.to_string_lossy().to_string());
                }
            }
        }
    }
    
    Ok(files)
}
```

### 2. HTTP client simples

```rust
use reqwest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = "https://api.themoviedb.org/3/movie/550";
    let res = reqwest::get(url).await?;
    let body = res.text().await?;
    println!("{}", body);
    Ok(())
}
```

---

## 💡 Dicas Específicas para MartinView

### Trabalhando com Stremio Core

```rust
use stremio_core::types::{Addon, Manifest, MetaItem};

// Stremio usa muitos types complexos
// Familiarize-se lendo a documentação deles

// Exemplo de criação de manifest
let manifest = Manifest {
    id: "local-media".to_string(),
    version: "1.0.0".to_string(),
    name: "Local Media".to_string(),
    // ... outros campos
};
```

### WASM Bindings

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn init_core() -> Result<JsValue, JsValue> {
    // Exporta função para JavaScript
    Ok(JsValue::from_str("Core initialized"))
}
```

---

**Lembre-se**: Rust tem uma curva de aprendizado íngreme, mas vale muito a pena! 🚀

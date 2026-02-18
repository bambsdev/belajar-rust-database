# Belajar Rust Database

Proyek pembelajaran tentang penggunaan **Rust** dengan **PostgreSQL** menggunakan library **SQLx**.

## � Daftar Isi

1. [Ringkasan Pembelajaran](#-ringkasan-pembelajaran)
   - [Koneksi Database](#1-koneksi-database)
   - [Query Operations](#2-query-operations)
   - [Result Mapping](#3-result-mapping)
   - [Prepared Statements](#4-prepared-statements)
   - [Data Types](#5-data-types)
   - [Transactions](#6-transactions)
   - [Auto Increment](#7-auto-increment)
2. [Database Schema](#-database-schema)
3. [Tech Stack](#-tech-stack)
4. [Dependencies](#-dependencies)
5. [Perintah Migrasi](#-perintah-migrasi)
6. [Key Takeaways](#-key-takeaways)

## �📚 Ringkasan Pembelajaran

### 1. **Koneksi Database**

- **Manual Connection**: Menggunakan `PgConnection::connect()` untuk membuat koneksi langsung ke PostgreSQL
- **Connection Pool**: Menggunakan `PgPoolOptions` untuk efisiensi koneksi
  - Max connections: 10
  - Min connections: 5
  - Acquire timeout: 5 detik
  - Idle timeout: 60 detik

### 2. **Query Operations**

#### Execute

- Digunakan untuk query yang **tidak menghasilkan nilai** (INSERT, DELETE, UPDATE)
- Contoh:
  ```rust
  query("insert into category(id, name, description) values ('A', 'contoh', 'contoh');")
      .execute(&pool)
      .await?;
  ```

#### Fetch Methods

- **fetch_optional**: Mengambil data dengan result `Option<Row>`, tidak error jika data tidak ditemukan
- **fetch_one**: Mengambil satu row, error jika tidak ada
- **fetch_all**: Mengambil semua row dalam bentuk `Vec`
- **fetch**: Menggunakan Stream (async iterator) untuk iterasi data secara efisien

### 3. **Result Mapping**

#### Manual Mapping

```rust
map(|row: PgRow| Category {
    id: row.get("id"),
    name: row.get("name"),
    description: row.get("description"),
})
```

#### Automatic Mapping (Recommended)

- Menggunakan derive macro `#[derive(FromRow)]`
- Kolom database harus sesuai dengan nama field struct

```rust
#[derive(Debug, FromRow)]
struct Category {
    id: String,
    name: String,
    description: String,
}

let result: Vec<Category> = query_as("select * from category")
    .fetch_all(&pool)
    .await?;
```

### 4. **Prepared Statements**

- Menggunakan parameter binding `$1, $2, $3, ...` untuk security dan performa
- Mencegah SQL injection

```rust
query("insert into category(id, name, description) values ($1, $2, $3);")
    .bind("B")
    .bind("Contoh Lagi")
    .bind("Contoh Deskripsi")
    .execute(&pool)
    .await?;
```

### 5. **Data Types**

- Bekerja dengan berbagai tipe data: `String`, `i32`, `NaiveDateTime` (dari chrono)
- Mapping otomatis antara PostgreSQL types dan Rust types

### 6. **Transactions**

- Menggunakan `pool.begin()` untuk memulai transaksi
- Bisa menjalankan multiple operations dalam satu transaksi
- `transaction.commit()` untuk menyimpan perubahan
- Jika ada error, transaksi otomatis di-rollback

```rust
let mut transaction = pool.begin().await?;
// multiple operations
transaction.commit().await?;
```

### 7. **Auto Increment**

#### Menggunakan RETURNING

```rust
let result = query("insert into sellers (name) values ($1) returning id")
    .bind("Contoh Name")
    .fetch_one(&pool)
    .await?;

let id: i32 = result.get("id");
```

#### Menggunakan lastval() dalam transaksi

```rust
let mut transaction = pool.begin().await?;
query("insert into sellers (name) values ($1)")
    .bind("Contoh Name")
    .execute(&mut *transaction)
    .await?;

let result = query("select lastval() as id")
    .fetch_one(&mut *transaction)
    .await?;
```

## 🗄️ Database Schema

### Table: categories

```sql
create table categories (
    id serial primary key,
    name varchar(100) not null
)
```

### Table: brands

```sql
create table brands (
    id serial primary key,
    name varchar(100) not null
)
```

### Table: sellers

```sql
-- Auto increment dengan lastval()
create table sellers (
    id serial primary key,
    name varchar(100) not null
)
```

## 🛠️ Tech Stack

- **Language**: Rust (Edition 2024)
- **Database**: PostgreSQL
- **ORM/Query Builder**: SQLx
- **Async Runtime**: Tokio
- **Date/Time**: Chrono

## 📋 Dependencies

```toml
chrono = "0.4.43"
futures = "0.3.32"
sqlx = { version = "0.8.6", features = ["runtime-tokio", "chrono", "postgres"] }
tokio = { version = "1.49.0", features = ["full"] }
```

## 🚀 Perintah Migrasi

```bash
# Membuat database (membaca config dari .env)
sqlx database create

# Membuat file migration baru
sqlx migrate add -r create_table_brands

# Menjalankan semua migration
sqlx migrate run

# Menjalankan migration sampai versi tertentu
sqlx migrate run --target-version 20260218094643

# Membatalkan migration terakhir
sqlx migrate revert

# Membatalkan migration sampai versi tertentu
sqlx migrate revert --target-version 20260218094643
```

## ✨ Key Takeaways

1. SQLx memberikan **type-safe** query dengan compile-time checking
2. **Connection pooling** importante untuk aplikasi yang scalable
3. **Prepared statements** menjaga keamanan dan performa
4. **Automatic mapping** dengan `FromRow` mempermudah kode
5. **Transactions** penting untuk data consistency
6. **Async/await** pattern dengan tokio untuk efisiensi I/O

---

**Tanggal Pembelajaran**: Februari 2026

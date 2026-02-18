-- Active: 1768836591541@@localhost@5432@belajar_rust_database
CREATE TABLE category (
    id VARCHAR(100) PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    description TEXT
)

SELECT * FROM category
# create table  - otomatis membaca file env untuk terkoneksi
sqlx database create

# buat file migration
sqlx migrate add -r create_table_brands

# menjalankan migrasi 
sqlx migrate run
sqlx migrate run --target-version 20260218094643

# membatalkan migrasi 
sqlx migrate revert
sqlx migrate revert --target-version 20260218094643




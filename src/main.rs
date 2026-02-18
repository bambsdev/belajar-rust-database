fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use chrono::{Local, NaiveDateTime};
    use futures::TryStreamExt;
    use sqlx::{
        Connection, Error, PgConnection, Pool, Postgres, Row,
        postgres::{PgPoolOptions, PgRow},
        prelude::FromRow,
        query, query_as,
    };

    // ! Chapter 1 : Test connection -> pendahuluan
    #[tokio::test]
    async fn test_manual_connection() -> Result<(), Error> {
        let url = "postgres://postgres:asdfasdf@localhost:5432/belajar_rust_database";
        let connection = PgConnection::connect(url).await?;

        connection.close().await?;
        Ok(())
    }

    // ! Chapter 2 : Connection Pool -> Untuk efisiensi koneksi
    // tanpa pool costnya akan mahal karena tutup buka koneksi

    async fn get_pool() -> Result<Pool<Postgres>, Error> {
        let url = "postgres://postgres:asdfasdf@localhost:5432/belajar_rust_database";
        PgPoolOptions::new()
            .max_connections(10)
            .min_connections(5)
            .acquire_timeout(Duration::from_secs(5))
            .idle_timeout(Duration::from_secs(60))
            .connect(url)
            .await
    }

    #[tokio::test]
    async fn test_pool_connection() -> Result<(), Error> {
        let pool = get_pool().await?;
        pool.close().await;
        Ok(())
    }

    // ! Capter ? : execute -> query yang tidak menghasilkan nilai, seperti insert dan delete, kalau select itu menghasilkan nilai
    #[tokio::test]
    async fn test_execute() -> Result<(), Error> {
        let pool = get_pool().await?;
        query("insert into category(id, name, description) values ('A', 'contoh', 'contoh');")
            .execute(&pool)
            .await?;
        Ok(())
    }
    // ! Capter ? : Prepare statement
    #[tokio::test]
    async fn test_prepare_statement_execute() -> Result<(), Error> {
        let pool = get_pool().await?;
        query("insert into category(id, name, description) values ($1, $2, $3);")
            .bind("B")
            .bind("Contoh Lagi")
            .bind("Contoh Deskripsi")
            .execute(&pool)
            .await?;
        Ok(())
    }

    // ! Chapter ? : Fetch -> untuk query yang menghasilkan nilai
    // ada banyak jenis fetch

    // ! Chapter ? : fetch_optional -> kalau gk ada data, gk error
    #[tokio::test]
    async fn test_fetch_optional() -> Result<(), Error> {
        let pool = get_pool().await?;

        let result = query("select * from category where id = $1")
            .bind("A")
            .fetch_optional(&pool)
            .await?;

        if let Some(row) = result {
            let id: String = row.get("id");
            let name: String = row.get("name");
            let description: String = row.get("description");
            println!(
                "id : {}, name : {}, description : {}",
                id, name, description
            );
        } else {
            println!("Data is not found");
        }
        Ok(())
    }
    // ! Chapter ? : fetch_one -> Harus ada, atau gk error
    #[tokio::test]
    async fn test_fetch_one() -> Result<(), Error> {
        let pool = get_pool().await?;

        let result = query("select * from category where id = $1")
            .bind("c")
            .fetch_one(&pool)
            .await?;

        let id: String = result.get("id");
        let name: String = result.get("name");
        let description: String = result.get("description");
        println!(
            "id : {}, name : {}, description : {}",
            id, name, description
        );
        Ok(())
    }
    // ! Chapter ? : fetch_all -> Banyak
    #[tokio::test]
    async fn test_fetch_all() -> Result<(), Error> {
        let pool = get_pool().await?;

        let result = query("select * from category").fetch_all(&pool).await?;
        for row in result {
            let id: String = row.get("id");
            let name: String = row.get("name");
            let description: String = row.get("description");
            println!(
                "id : {}, name : {}, description : {}",
                id, name, description
            );
        }
        Ok(())
    }
    // ! Chapter ? : fetch -> Stream (versi async dari iterator)
    #[tokio::test]
    async fn test_fetch() -> Result<(), Error> {
        let pool = get_pool().await?;

        let mut result = query("select * from category").fetch(&pool);
        while let Some(row) = result.try_next().await? {
            let id: String = row.get("id");
            let name: String = row.get("name");
            let description: String = row.get("description");
            println!(
                "id : {}, name : {}, description : {}",
                id, name, description
            );
        }
        Ok(())
    }
    // ! Chapter ? : Result Mapping
    #[derive(Debug, FromRow)]
    #[allow(dead_code)]
    struct Category {
        id: String,
        name: String,
        description: String,
    }

    #[tokio::test]
    async fn test_mapping() -> Result<(), Error> {
        let pool = get_pool().await?;

        let result = query("select * from category")
            .map(|row: PgRow| Category {
                id: row.get("id"),
                name: row.get("name"),
                description: row.get("description"),
            })
            .fetch_all(&pool)
            .await?;

        for category in result {
            println!("{:?}", category);
        }
        Ok(())
    }
    // ! Chapter ? : Automatic Result Mapping
    // kolom di database dan field di struct harus sama

    #[tokio::test]
    async fn test_mapping_automatic() -> Result<(), Error> {
        let pool = get_pool().await?;

        let result: Vec<Category> = query_as("select * from category").fetch_all(&pool).await?;

        for category in result {
            println!("{:?}", category);
        }
        Ok(())
    }
    // ! Chapter ? : Data type

    #[tokio::test]
    async fn test_insert_brand() -> Result<(), Error> {
        let pool = get_pool().await?;

        query("insert into brands (id, name, description, created_at, updated_at) values ($1, $2, $3, $4, $5)").bind("A").bind("Contoh Name").bind("Contoh Description").bind(Local::now().naive_local()).bind(Local::now().naive_local()).execute(&pool).await?;

        Ok(())
    }
    #[derive(Debug, FromRow)]
    #[allow(dead_code)]
    struct Brand {
        id: String,
        name: String,
        description: String,
        created_at: NaiveDateTime,
        updated_at: NaiveDateTime,
    }

    #[tokio::test]
    async fn test_result_mapping_brand() -> Result<(), Error> {
        let pool = get_pool().await?;

        let result: Vec<Brand> = sqlx::query_as("select * from brands")
            .fetch_all(&pool)
            .await?;

        for brand in result {
            println!("{:?}", brand);
        }

        Ok(())
    }
    // ! Chapter ? : Data type
    #[tokio::test]
    async fn test_transaction() -> Result<(), Error> {
        let pool = get_pool().await?;
        let mut transaction = pool.begin().await?;

        query("insert into brands (id, name, description, created_at, updated_at) values ($1, $2, $3, $4, $5)")
        .bind("D")
        .bind("Contoh Name")
        .bind("Contoh Description")
        .bind(Local::now().naive_local())
        .bind(Local::now().naive_local())
        .execute(&mut *transaction).await?;

        query("insert into brands (id, name, description, created_at, updated_at) values ($1, $2, $3, $4, $5)")
        .bind("C")
        .bind("Contoh Name")
        .bind("Contoh Description")
        .bind(Local::now().naive_local())
        .bind(Local::now().naive_local())
        .execute(&mut *transaction).await?;

        transaction.commit().await?;

        Ok(())
    }
    // ! Chapter ? : Auto Increment
    #[tokio::test]
    async fn test_auto_increment() -> Result<(), Error> {
        let pool = get_pool().await?;

        let result = query("insert into sellers (name) values ($1) returning id")
            .bind("Contoh Name")
            .fetch_one(&pool)
            .await?;

        let id: i32 = result.get("id");
        println!("ID : {}", id);

        Ok(())
    }
    // ! Chapter ? : Auto Increment with transaction
    #[tokio::test]
    async fn test_auto_increment_with_transaction() -> Result<(), Error> {
        let pool = get_pool().await?;
        let mut transaction = pool.begin().await?;

        query("insert into sellers (name) values ($1)")
            .bind("Contoh Name")
            .execute(&mut *transaction)
            .await?;

        let result = query("select lastval() as id")
            .fetch_one(&mut *transaction)
            .await?;

        let id: i32 = result.get_unchecked("id");
        println!("ID : {}", id);

        Ok(())
    }
}

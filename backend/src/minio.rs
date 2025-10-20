use http::Method;
use minio::s3::{Client, error::Error, types::S3Api};

pub enum MinioClient {
    DefaultClient(Client),
    #[cfg(test)]
    MockClient(MockClient),
}

#[cfg(test)]
pub struct MockClient;

pub struct Minio {
    client: MinioClient,
    pub bucket: String,
    pub endpoint: String,
}

impl Minio {
    pub fn from(client: Client, bucket: String, endpoint: String) -> Self {
        Minio {
            client: MinioClient::DefaultClient(client),
            bucket,
            endpoint,
        }
    }

    #[cfg(not(tarpaulin_include))]
    #[cfg(test)]
    pub fn mock() -> Self {
        Minio {
            client: MinioClient::MockClient(MockClient),
            bucket: String::new(),
            endpoint: String::new(),
        }
    }

    pub async fn has_object(&self, media_id: impl Into<String>) -> bool {
        match &self.client {
            MinioClient::DefaultClient(client) => client
                .get_object(self.bucket.clone(), media_id)
                .send()
                .await
                .is_ok(),
            #[cfg(test)]
            MinioClient::MockClient(_) => false,
        }
    }

    pub async fn generate_presigned_object_url(
        &self,
        id: impl Into<String>,
        method: Method,
    ) -> Result<String, Error> {
        match &self.client {
            MinioClient::DefaultClient(client) => client
                .get_presigned_object_url(self.bucket.clone(), id, method)
                .send()
                .await
                .map(|res| res.url),
            #[cfg(test)]
            MinioClient::MockClient(_) => {
                Ok("https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string())
            }
        }
    }

    pub fn generate_object_url(&self, id: &str) -> String {
        format!("{}/{}/{}", self.endpoint, self.bucket, id)
    }
}

#[cfg(test)]
mod tests {
    use http::Method;
    use minio::s3::{Client, creds::StaticProvider};

    use crate::minio::Minio;

    #[cfg(test)]
    fn get_nonfake_client() -> Minio {
        let provider = StaticProvider::new("user", "password", None);
        let client = Client::new(
            "http://localhost:9000".parse().unwrap(),
            Some(Box::new(provider)),
            None,
            None,
        )
        .unwrap();
        Minio::from(
            client.clone(),
            "bucket".to_string(),
            "http://localhost:9000".to_string(),
        )
    }

    #[test]
    fn test_constructor() {
        let provider = StaticProvider::new("user", "password", None);
        let client = Client::new(
            "http://localhost:9000".parse().unwrap(),
            Some(Box::new(provider)),
            None,
            None,
        )
        .unwrap();
        let minio = Minio::from(
            client.clone(),
            "bucket".to_string(),
            "http://localhost:9000".to_string(),
        );
        assert!(minio.bucket == "bucket".to_string());
        assert!(minio.endpoint == "http://localhost:9000".to_string());
    }

    #[async_std::test]
    async fn test_has_object() {
        let minio = Minio::mock();
        assert!(!minio.has_object("ralf_schuhmacher").await);
    }

    #[async_std::test]
    async fn test_get_presigned() {
        let minio = Minio::mock();
        assert!(
            minio
                .generate_presigned_object_url("ralf_schuhmacher", Method::GET)
                .await
                .is_ok_and(|s| s == "https://www.youtube.com/watch?v=dQw4w9WgXcQ")
        );
    }

    #[test]
    fn test_object_presigned() {
        let minio = Minio::mock();
        assert_eq!(
            minio.generate_object_url("ralf_schuhmacher"),
            "//ralf_schuhmacher"
        );
    }

    #[async_std::test]
    async fn test_has_object_real() {
        let minio = get_nonfake_client();
        assert!(!minio.has_object("ralf_schuhmacher").await);
    }

    #[async_std::test]
    async fn test_get_presigned_real() {
        let minio = get_nonfake_client();
        assert!(
            minio
                .generate_presigned_object_url("ralf_schuhmacher", Method::GET)
                .await
                .is_err()
        );
    }
}

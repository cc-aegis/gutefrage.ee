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

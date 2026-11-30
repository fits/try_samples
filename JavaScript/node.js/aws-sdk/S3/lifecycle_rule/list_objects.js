import { S3Client, ListObjectsV2Command } from '@aws-sdk/client-s3'

const bucketName = process.argv[2]
const prefix = process.argv[3]

const client = new S3Client({})

const res = await client.send(new ListObjectsV2Command({
    Bucket: bucketName,
    Prefix: prefix
}))

res.Contents?.forEach(c => console.log(c))

import { S3Client, CreateBucketCommand } from '@aws-sdk/client-s3'

const bucketName = process.argv[2]

console.log(`bucket: ${bucketName}`)

const client = new S3Client({})

const res = await client.send(new CreateBucketCommand({
    Bucket: bucketName,
}))

console.log(res)

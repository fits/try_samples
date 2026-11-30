import { S3Client, PutObjectCommand } from '@aws-sdk/client-s3'

const bucketName = process.argv[2]
const key = process.argv[3]
const body = process.argv[4]

const client = new S3Client({})

const res = await client.send(new PutObjectCommand({
    Bucket: bucketName,
    Key: key,
    Body: body
}))

console.log(res)

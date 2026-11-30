import { S3Client, GetBucketLifecycleConfigurationCommand } from '@aws-sdk/client-s3'

const bucketName = process.argv[2]

const client = new S3Client({})

try {
    const res = await client.send(new GetBucketLifecycleConfigurationCommand({
        Bucket: bucketName,
    }));

    res.Rules.forEach(r => console.log(r))

} catch(e) {
    console.log(`error: ${e.Code}`)
}

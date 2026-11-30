import { 
    S3Client, 
    GetBucketLifecycleConfigurationCommand,
    PutBucketLifecycleConfigurationCommand,
} from '@aws-sdk/client-s3'

const MAX_RULES_NUM = 1000

const bucketName = process.argv[2]
const prefix = process.argv[3]

const client = new S3Client({})

const getCurrentRules = async () => {
    try {
        const res = await client.send(new GetBucketLifecycleConfigurationCommand({
            Bucket: bucketName,
        }));

        return res.Rules ?? []

    } catch(e) {
        if (e.Code === 'NoSuchLifecycleConfiguration') {
            return []
        }
        throw e
    }    
}

const rules = await getCurrentRules()

if (rules.length < MAX_RULES_NUM && rules.findIndex(x => x.Filter?.Prefix === prefix) < 0) {
    rules.push({
        Expiration: {
            Days: 1,
        },
        Filter: {
            Prefix: prefix
        },
    })
}

const res = await client.send(new PutBucketLifecycleConfigurationCommand({
    Bucket: bucketName,
    LifecycleConfiguration: {
        Rules: rules,
    },
}))

console.log(res)

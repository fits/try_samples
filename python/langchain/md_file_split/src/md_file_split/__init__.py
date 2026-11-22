from langchain_community.document_loaders import DirectoryLoader, TextLoader
import sys

def main() -> None:
    path = sys.argv[1]

    loader = DirectoryLoader(
        path=path,
        glob="**/*.md",
        loader_cls=TextLoader,
    )

    docs = loader.load_and_split()

    for d in docs:
        print(f"source={d.metadata['source']}, content={d.page_content[:20]}")

    print(f"# doc len={len(docs)}")

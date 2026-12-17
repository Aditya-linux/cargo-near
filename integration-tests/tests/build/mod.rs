use crate::util;
use cargo_near_build::near_abi::{AbiParameters, AbiRoot};
use cargo_near_integration_tests::build_fn;
use cargo_near_integration_tests::{abi_schema_fixture, build_with};
use function_name::named;

mod dynamic_max_rustc;
mod opts;
mod toolchain;

#[tokio::test]
#[named]
async fn test_build_simple() -> testresult::TestResult {
    let build_result = build_fn! {
        /// Adds `a` and `b`.
        pub fn add(&self, a: u32, b: u32) -> u32 {
            a + b
        }
    };
    let mut abi_root = build_result.abi_root.unwrap();
    assert_eq!(abi_root.body.functions.len(), 2);
    let function = &abi_root.body.functions[0];
    assert_eq!(function.name, "add");
    assert_eq!(function.doc.as_ref().unwrap(), " Adds `a` and `b`.");

    // WASM hash is not included in the embedded ABI
    abi_root.metadata.wasm_hash = None;
    assert_eq!(
        util::fetch_contract_abi(&build_result.wasm).await?,
        abi_root
    );

    assert!(build_result.abi_compressed.is_some());

    util::test_add(&build_result.wasm).await?;

    Ok(())
}

#[tokio::test]
#[named]
async fn test_build_body_schema_0_5() -> testresult::TestResult {
    let build_result = abi_schema_fixture!(build_with, "0.5.0");
    let mut abi_root = build_result.abi_root.unwrap();

    assert_eq!(abi_root.schema_version, "0.5.0");
    let execute = abi_root
        .body
        .functions
        .iter()
        .find(|function| function.name == "execute")
        .unwrap();
    let AbiParameters::JsonBody { body_schema } = &execute.params else {
        panic!("expected whole-body JSON params");
    };
    assert_eq!(
        serde_json::to_value(body_schema)?,
        serde_json::json!({"$ref": "#/definitions/Request"})
    );
    let request = abi_root
        .body
        .root_schema
        .definitions
        .get("Request")
        .unwrap();
    let request = serde_json::to_value(request)?;
    assert_eq!(request["required"], serde_json::json!(["data"]));
    assert_eq!(request["properties"]["data"]["type"], "string");
    assert_eq!(request["properties"]["flag"]["type"], "boolean");

    let add = abi_root
        .body
        .functions
        .iter()
        .find(|function| function.name == "add")
        .unwrap();
    let AbiParameters::Json { args } = &add.params else {
        panic!("expected named JSON params");
    };
    assert_eq!(
        args.iter().map(|arg| arg.name.as_str()).collect::<Vec<_>>(),
        ["a", "b"]
    );

    let decoded = zstd::decode_all(build_result.abi_compressed.unwrap().as_slice())?;
    let decoded_abi: AbiRoot = serde_json::from_slice(&decoded)?;

    abi_root.metadata.wasm_hash = None;
    assert_eq!(decoded_abi, abi_root);
    assert_eq!(
        util::fetch_contract_abi(&build_result.wasm).await?,
        abi_root
    );

    Ok(())
}

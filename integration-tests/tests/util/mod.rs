use cargo_near_build::near_abi::{AbiBorshParameter, AbiJsonParameter, AbiParameters, AbiRoot};
use serde_json::json;

/// Utility method to test that the `add` function is available and works as intended
pub async fn test_add(wasm: &[u8]) -> cargo_near::CliResult {
    let worker = near_workspaces::sandbox().await?;
    let contract = worker.dev_deploy(wasm).await?;
    let outcome = contract
        .call("add")
        .args_json(json!({
            "a": 2u32,
            "b": 3u32,
        }))
        .view()
        .await?;
    assert_eq!(outcome.json::<u32>()?, 5);
    Ok(())
}

pub async fn fetch_contract_abi(wasm: &[u8]) -> testresult::TestResult<AbiRoot> {
    let worker = near_workspaces::sandbox().await?;
    let contract = worker.dev_deploy(wasm).await?;
    let outcome = contract.call("__contract_abi").view().await?;
    let outcome_json = zstd::decode_all(outcome.result.as_slice())?;
    Ok(serde_json::from_slice::<AbiRoot>(&outcome_json)?)
}

pub fn assert_body_schema_abi(abi_root: &AbiRoot) {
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
        serde_json::to_value(body_schema).unwrap(),
        json!({"$ref": "#/definitions/Request"})
    );

    let request = abi_root
        .body
        .root_schema
        .definitions
        .get("Request")
        .unwrap();
    let request = serde_json::to_value(request).unwrap();
    assert_eq!(request["required"], json!(["data"]));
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
}

pub trait AsBorshSchema {
    fn borsh_schemas(&self) -> &[AbiBorshParameter];
}

impl AsBorshSchema for AbiParameters {
    fn borsh_schemas(&self) -> &[AbiBorshParameter] {
        if let AbiParameters::Borsh { args } = &self {
            args
        } else {
            panic!("Expected Borsh serialization type, but got {:?}", self);
        }
    }
}

pub trait AsJsonSchema {
    fn json_schemas(&self) -> &[AbiJsonParameter];
}

impl AsJsonSchema for AbiParameters {
    fn json_schemas(&self) -> &[AbiJsonParameter] {
        if let AbiParameters::Json { args } = &self {
            args
        } else {
            panic!("Expected JSON serialization type, but got {:?}", self);
        }
    }
}

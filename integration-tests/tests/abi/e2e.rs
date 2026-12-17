use cargo_near_build::near_abi::{
    AbiFunction, AbiFunctionKind, AbiJsonParameter, AbiParameters, AbiType,
};
use cargo_near_integration_tests::{abi_schema_fixture, generate_abi_fn, generate_abi_with};
use function_name::named;
use schemars::r#gen::SchemaGenerator;

#[test]
#[named]
fn test_simple_function() -> cargo_near::CliResult {
    let abi_root = generate_abi_fn! {
        pub fn add(&self, a: u32, b: u32) -> u32 {
            a + b
        }
    };

    assert_eq!(abi_root.schema_version, "0.4.0");
    assert_eq!(abi_root.body.functions.len(), 2);
    let function = &abi_root.body.functions[0];
    let u32_schema = SchemaGenerator::default().subschema_for::<u32>();
    assert_eq!(
        function,
        &AbiFunction {
            name: "add".to_string(),
            doc: None,
            kind: AbiFunctionKind::View,
            modifiers: vec![],
            params: AbiParameters::Json {
                args: vec![
                    AbiJsonParameter {
                        name: "a".to_string(),
                        type_schema: u32_schema.clone(),
                    },
                    AbiJsonParameter {
                        name: "b".to_string(),
                        type_schema: u32_schema.clone(),
                    }
                ],
            },
            callbacks: vec![],
            callbacks_vec: None,
            result: Some(AbiType::Json {
                type_schema: u32_schema,
            })
        }
    );

    Ok(())
}

#[test]
#[named]
fn test_body_schema_0_5() -> cargo_near::CliResult {
    let abi_root = abi_schema_fixture!(generate_abi_with, "0.5.0");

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
        serde_json::json!({"$ref": "#/definitions/Request"})
    );

    let request = abi_root
        .body
        .root_schema
        .definitions
        .get("Request")
        .unwrap();
    let request = serde_json::to_value(request).unwrap();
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

    Ok(())
}

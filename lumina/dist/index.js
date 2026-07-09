import { Buffer } from "buffer";
import { Client as ContractClient, Spec as ContractSpec, } from "@stellar/stellar-sdk/contract";
export * from "@stellar/stellar-sdk";
export * as contract from "@stellar/stellar-sdk/contract";
export * as rpc from "@stellar/stellar-sdk/rpc";
if (typeof window !== "undefined") {
    //@ts-ignore Buffer exists
    window.Buffer = window.Buffer || Buffer;
}
export const networks = {
    testnet: {
        networkPassphrase: "Test SDF Network ; September 2015",
        contractId: "CADJC5Y7UVWIQ72ENKWF3N7ZIKIEU3I75G6SABPGZZUEWURBRRH6ZQST",
    }
};
export class Client extends ContractClient {
    options;
    static async deploy(
    /** Options for initializing a Client as well as for calling a method, with extras specific to deploying. */
    options) {
        return ContractClient.deploy(null, options);
    }
    constructor(options) {
        super(new ContractSpec(["AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABAAAAAEAAAAAAAAACkNvbGxhdGVyYWwAAAAAAAEAAAATAAAAAQAAAAAAAAAERGVidAAAAAEAAAATAAAAAAAAAAAAAAAITHR2TGltaXQAAAAAAAAAAAAAAA9Db2xsYXRlcmFsVG9rZW4A",
            "AAAAAAAAAAAAAAAEaW5pdAAAAAEAAAAAAAAADXRva2VuX2FkZHJlc3MAAAAAAAATAAAAAA==",
            "AAAAAAAAAAAAAAAFc3BlbmQAAAAAAAACAAAAAAAAAAR1c2VyAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAA==",
            "AAAAAAAAAAAAAAAHZGVwb3NpdAAAAAACAAAAAAAAAAR1c2VyAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAA==",
            "AAAAAAAAAAAAAAAIZ2V0X2RlYnQAAAABAAAAAAAAAAR1c2VyAAAAEwAAAAEAAAAL",
            "AAAAAAAAAAAAAAAId2l0aGRyYXcAAAACAAAAAAAAAAR1c2VyAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAA==",
            "AAAAAAAAAAAAAAALb2Zmc2V0X2RlYnQAAAAAAgAAAAAAAAAEdXNlcgAAABMAAAAAAAAADHlpZWxkX2Ftb3VudAAAAAsAAAAA",
            "AAAAAAAAAAAAAAAOZ2V0X2NvbGxhdGVyYWwAAAAAAAEAAAAAAAAABHVzZXIAAAATAAAAAQAAAAs="]), options);
        this.options = options;
    }
    fromJSON = {
        init: (this.txFromJSON),
        spend: (this.txFromJSON),
        deposit: (this.txFromJSON),
        get_debt: (this.txFromJSON),
        withdraw: (this.txFromJSON),
        offset_debt: (this.txFromJSON),
        get_collateral: (this.txFromJSON)
    };
}

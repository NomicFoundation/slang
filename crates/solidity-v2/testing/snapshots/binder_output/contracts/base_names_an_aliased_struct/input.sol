// ---- path: main.sol
pragma solidity *;

// A base must be a contract or an interface. Naming a struct through an import
// alias is reported, but the reference still points at the alias.
import {S as T} from "lib.sol";

contract C is T {}

// ---- path: lib.sol
pragma solidity *;

struct S {
    uint256 a;
}

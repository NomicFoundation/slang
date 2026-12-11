pragma solidity *;

library Cast {
    function widen(function(uint256) internal pure returns (uint256) fn)
        internal
        pure
        returns (function(uint256, uint256) internal pure returns (uint256) widened)
    {
        assembly {
            widened := fn
        }
    }
}

contract C {
    using Cast for function(uint256) internal pure returns (uint256);

    function one(uint256 a) private pure returns (uint256) {
        return a;
    }

    // A private function has an internal function type, so `widen` is
    // attached to it.
    function f(uint256 a, uint256 b) external pure returns (uint256) {
        return one.widen()(a, b);
    }
}

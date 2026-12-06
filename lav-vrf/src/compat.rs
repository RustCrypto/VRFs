//! Names originally exported by the C translation, re-exported at their old paths.

pub use core::primitive::{
    i8 as int8_t, i16 as int16_t, i32 as int32_t, i64 as int64_t, u8 as uint8_t, u16 as uint16_t,
    u32 as uint32_t, u64 as uint64_t, usize as size_t,
};

pub use crate::{
    lanes::{
        lanes::{
            LanesProof as LANES_PROOF, LanesPublicCommitment as LANES_COM_PUB,
            LanesPublicParams as LANES_PP, LanesSecretCommitment as LANES_COM_SEC,
            LanesUlp as LANES_ULP,
        },
        lanes_mp::{
            LanesMpProof as LANES_MP_PROOF, LanesMpProverInput as LANES_MP_PROVE_IN,
            LanesMpVerifierInput as LANES_MP_VER,
        },
        lanes_rqhat::{
            LanesRqhat as LANES_Rqhat, LanesRqhat16 as LANES_Rqhat_16,
            lanes_rqhat_inner_product_b0 as lanes_rqhat_inner_product_B0,
            lanes_rqhat_inner_product_nomodqhat_b0 as lanes_rqhat_inner_product_nomodqhat_B0,
        },
    },
    lanes_plus::{
        lanes_plus::{
            LanesPlusProof as LANES_PLUS_PROOF, LanesPlusPublicCommitment as LANES_PLUS_COM_PUB,
            LanesPlusPublicParams as LANES_PLUS_PP, LanesPlusRho as LANES_PLUS_RHO,
            LanesPlusSecretCommitment as LANES_PLUS_COM_SEC, LanesPlusUlp as LANES_PLUS_ULP,
        },
        lanes_plus_rq::{LanesPlusRq as LANES_PLUS_Rq, LanesPlusRqCrt as LANES_PLUS_Rq_CRT},
    },
    lav::lav::{
        LavOutput as LAV_VRF, LavPublicKey as LAV_PK, LavPublicParams as LAV_PP,
        LavSecretKey as LAV_SK,
    },
    prg::aes256ctr::Aes256Ctr as aes256ctr_ctx,
    rounding::{RoundingProof as R_PROOF, RoundingPublicParams as R_PP, RoundingUlp as R_ULP},
};

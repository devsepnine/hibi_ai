# 명명 규칙

일관된 이름 지정을 통해 파이프라인 자동화, 엔진 가져오기 및 팀 협업이 가능합니다.

## 접두사 표준

| 유형 | 접두사 | 예 |
|------|--------|---------|
| 컬렉션 | `COL_` | `COL_Environment`, `COL_Props_Hero` |
| 메시 | `SM_` | `SM_Console_Panel_A` |
| 재질 | `MAT_` | `MAT_Metal_Brushed_Steel` |
| 텍스처 | `T_` | `T_Console_N`, `T_Console_BC` |
| 애니메이션 | `AN_` | `AN_Door_Open` |
| 아마추어 | `ARM_` | `ARM_Robot_Loader` |
| 지오메트리 노드 그룹 | `GN_` | `GN_Scatter_Rocks` |
| 카메라 렌더링 | `CAM_` | `CAM_Hero_Shot_01` |
| 조명 | `LGT_` | `LGT_Key_Main` |

## 메시 명명 패턴

```
SM_[Category]_[Descriptor]_[Variant]

Examples:
SM_Weapon_Rifle_A
SM_Prop_Crate_Wood_01
SM_Env_Wall_Module_2m
SM_Char_Hero_Body
```

## 재질 명명 패턴

```
MAT_[SurfaceType]_[Descriptor]

Examples:
MAT_Metal_Painted_Red
MAT_Fabric_Canvas_Dirty
MAT_Glass_Frosted
MAT_Emissive_Screen_Green
```

## 텍스처 명명 패턴

```
T_[Asset]_[MapType]

Map suffixes:
_BC  Base Color / Albedo
_N   Normal
_ORM Occlusion/Roughness/Metallic packed
_R   Roughness
_M   Metallic
_AO  Ambient Occlusion
_E   Emission
_H   Height
```

## 컬렉션 계층

```
COL_ProjectName
├── COL_Reference
├── COL_Blockout
├── COL_Geo
│   ├── COL_Geo_Hero
│   ├── COL_Geo_Background
│   └── COL_Geo_LOD
├── COL_Collision
├── COL_Lights
├── COL_Cameras
└── COL_Export
```

## LOD 명명

```
SM_AssetName_LOD0   (highest detail)
SM_AssetName_LOD1
SM_AssetName_LOD2
SM_AssetName_LOD3   (lowest / impostor)
```

## 충돌 이름 지정

Unreal 정적 메시 `SM_AssetName`에 상자 충돌체를 붙일 때는 `UBX_SM_AssetName_01`, 볼록 충돌체를 붙일 때는 `UCX_SM_AssetName_01`을 사용한다. 렌더 메시와 충돌 메시를 같은 FBX로 내보낸다. [엔진별 충돌 메시 이름](../collision-proxy/engine-naming-ko.md)

## 규칙

- 밑줄을 구분 기호로 사용하여 접두사 뒤에 PascalCase를 사용하세요.
- 공백이 없습니다. 밑줄을 사용하세요
- 순차 번호: `_1`, `_2`가 아닌 `_01`, `_02`
- 일반적인 것이 아닌 설명적인 `SM_Thing`는 유효하지 않습니다.
- 메시 이름을 1:1인 재질 인스턴스와 일치시킵니다.
- 엔진 호환성을 위해 이름을 64자 미만으로 유지하세요.

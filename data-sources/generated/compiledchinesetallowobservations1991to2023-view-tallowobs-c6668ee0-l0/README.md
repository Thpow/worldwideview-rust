# TallowObs

WorldWideView Rust data-source package for `arcgis.c6668ee03e02.l0`.

ArcGIS FeatureServer layer 'TallowObs' from 'CompiledChineseTallowObservations1991To2023 view'. Chinese tallow (Triadica sebifera) compiled verified observations from Citizen Science platforms (iNaturalist and EDDMapS) and USFS Forest Inventory and Analysis (FIA) Program as reported in the Southern Research Station led paper Bataineh, M. M., Fraser, J. S., & Pile Knapp, L. S. (2024). Characterization of Chinese tallow invasion in the Southern

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c6668ee03e024284a0da93e00c4ba74d
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/CompiledChineseTallowObservations1991To2023_view/FeatureServer
- Layer: `TallowObs` (`esriGeometryPoint`)
- Owner: `USFS_SouthernResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

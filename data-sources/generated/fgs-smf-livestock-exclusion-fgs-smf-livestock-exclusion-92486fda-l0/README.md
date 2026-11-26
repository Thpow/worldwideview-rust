# FGS SMF Livestock Exclusion

WorldWideView Rust data-source package for `arcgis.92486fdacfb7.l0`.

ArcGIS FeatureServer layer 'FGS_SMF_Livestock_Exclusion' from 'FGS SMF Livestock Exclusion'. This dataset identifies areas approved for Livestock Exclusion under FGS. This option aims to bring native woodland back into active management by excluding livestock.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=92486fdacfb741b18734b9f74f599f5e
- Service: https://services9.arcgis.com/RCPJF8Z8BrfjscvL/arcgis/rest/services/FGS_SMF_Livestock_Exclusion/FeatureServer
- Layer: `FGS_SMF_Livestock_Exclusion` (`esriGeometryPolygon`)
- Owner: `Scottish.Forestry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

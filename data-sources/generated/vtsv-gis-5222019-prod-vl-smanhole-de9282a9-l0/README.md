# VTSV GIS 5222019 Prod VL — smanhole

WorldWideView Rust data-source package for `arcgis.de9282a98b66.l0`.

ArcGIS FeatureServer layer 'smanhole' from 'VTSV_GIS_5222019_Prod_VL'. Zoning map created by former VTSV staff, SAGE GIS llc. This map package aims to build reliable valid data for the planning director and will serve as a baseline for 2019 VTSV planning and zoning.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de9282a98b664e3c8bf612f37f81cc98
- Service: https://services7.arcgis.com/7Oitys6FI8gOlxlr/arcgis/rest/services/VTSV_GIS_5222019_Prod_VL/FeatureServer
- Layer: `smanhole` (`esriGeometryPoint`)
- Owner: `pnicholson_VTSV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Dams (USDOT BTS)

WorldWideView Rust data-source package for `arcgis.7215635eed42.l0`.

ArcGIS FeatureServer layer 'Dams' from 'Dams'. The National Inventory of Dams documents more than 90,000 dams in the U.S. and its territories. It serves as a national resource to support awareness of dams.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7215635eed4241099d9b26a84ac9d6fa
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Dams/FeatureServer
- Layer: `Dams` (`esriGeometryPoint`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

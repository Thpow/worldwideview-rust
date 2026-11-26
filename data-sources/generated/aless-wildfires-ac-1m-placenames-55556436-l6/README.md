# ALESS Wildfires — AC 1M PlaceNames

WorldWideView Rust data-source package for `arcgis.5555643637a3.l6`.

ArcGIS FeatureServer layer 'AC_1M_PlaceNames' from 'ALESS_Wildfires'. A map created for Arrow Lakes Environmental Stewardship Society, showcasing historical and current wildfires

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5555643637a34d708c8c9023d4838cca
- Service: https://services2.arcgis.com/Atlhpf089cGUuFTD/arcgis/rest/services/ALESS_Wildfires/FeatureServer
- Layer: `AC_1M_PlaceNames` (`esriGeometryPoint`)
- Owner: `kellyhodder_Selkirk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Landcharges Map Data — Building Control Point

WorldWideView Rust data-source package for `arcgis.5bc6961f8e37.l14`.

ArcGIS FeatureServer layer 'Building_Control_Point' from 'Landcharges_Map_Data'. UDC Land Charges

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5bc6961f8e374613bd59c82894fa93f7
- Service: https://services.arcgis.com/wDcUiJYKtMulHM03/arcgis/rest/services/Landcharges_Map_Data_new/FeatureServer
- Layer: `Building_Control_Point` (`esriGeometryPoint`)
- Owner: `uttlesford1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

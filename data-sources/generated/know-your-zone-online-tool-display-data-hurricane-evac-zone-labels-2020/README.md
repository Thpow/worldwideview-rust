# Know Your Zone Online Tool - display data — Hurricane Evac Zone Labels 2020

WorldWideView Rust data-source package for `arcgis.8156a711a668.l0`.

ArcGIS FeatureServer layer 'Hurricane_Evac_Zone_Labels_2020' from 'Know Your Zone Online Tool - display data'. Display data to be used in conjunction with the Virginia Hurricane Evacuation Zone data in the public tool.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8156a711a6684dd5a9d5a3886ce3d9b2
- Service: https://services3.arcgis.com/qVupYidwzMKkDQzr/arcgis/rest/services/KYZ_display_data/FeatureServer
- Layer: `Hurricane_Evac_Zone_Labels_2020` (`esriGeometryPoint`)
- Owner: `gis.vdem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

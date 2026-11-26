# Hawker Centres

WorldWideView Rust data-source package for `arcgis.7213d73d23f4.l1`.

ArcGIS FeatureServer layer 'Hawker Centres' from 'Hawker Centres'. The map shows the location of hawker centres. Dataset includes information name and address of hawker centre, number of food stalls and market stalls, a brief description of the hawker centre, and year it was built or upgraded. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7213d73d23f44c36bea6b890616180e3
- Service: https://services5.arcgis.com/XqaKEQIgV03geG0E/arcgis/rest/services/Hawker_Centre/FeatureServer
- Layer: `Hawker Centres` (`esriGeometryPoint`)
- Owner: `GY_admin7`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

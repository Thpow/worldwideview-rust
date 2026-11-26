# Special Areas of Conservation

WorldWideView Rust data-source package for `arcgis.7e07a1bb1e29.l0`.

ArcGIS FeatureServer layer 'Special Areas of Conservation' from 'Special Areas of Conservation'. SACs in Scotland are designated by Scottish Ministers under the EC Habitats Directive. They are areas which have been identified as best representing the range and variety within the European Union of habitats and (non-bird) species listed on Annexes I and II to the Directive.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7e07a1bb1e294d109c40d2327e3c316d
- Service: https://services1.arcgis.com/LM9GyVFsughzHdbO/arcgis/rest/services/Special_Areas_of_Conservation/FeatureServer
- Layer: `Special Areas of Conservation` (`esriGeometryPolygon`)
- Owner: `SNH_Maps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

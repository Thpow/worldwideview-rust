# Deutsche Bahn Inspire Netz — DB Inspire Railway Station Node

WorldWideView Rust data-source package for `arcgis.36306b8d3e48.l0`.

ArcGIS FeatureServer layer 'DB INSPIRE RailwayStationNode' from 'Deutsche Bahn INSPIRE Netz'. Schienenverkehrsnetz gemäß INSPIRE der DB Netz AG. Datensatz wird nicht mehr aktualisiert!

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36306b8d3e484d759fcb5dd42669e59d
- Service: https://services2.arcgis.com/jUpNdisbWqRpMo35/arcgis/rest/services/DB_INSPIRE_Netz/FeatureServer
- Layer: `DB INSPIRE RailwayStationNode` (`esriGeometryPoint`)
- Owner: `esri_DE_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

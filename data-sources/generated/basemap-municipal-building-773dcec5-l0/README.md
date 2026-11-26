# Basemap — Municipal Building

WorldWideView Rust data-source package for `arcgis.773dcec54005.l0`.

ArcGIS FeatureServer layer 'Municipal Building' from 'Basemap'. City of Colleyville Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=773dcec5400549cfbef1c1b6eddce1f9
- Service: https://services3.arcgis.com/sBPeNRqI2rE8sfwz/arcgis/rest/services/Basemap/FeatureServer
- Layer: `Municipal Building` (`esriGeometryPoint`)
- Owner: `etangadunrat`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# EV Locations

WorldWideView Rust data-source package for `arcgis.60da4ac754db.l0`.

ArcGIS FeatureServer layer 'EV Locations' from 'EV Locations'. AGOL feature layer to show locations of EV charging stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=60da4ac754db4c72bd5596ba533cf8f7
- Service: https://services.arcgis.com/nQgBxn6WXyRCKVUz/arcgis/rest/services/EV_Locations/FeatureServer
- Layer: `EV Locations` (`esriGeometryPoint`)
- Owner: `jhodny@Newark.de.us_CityOfNewarkDE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

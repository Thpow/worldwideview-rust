# Essential Fish Habitat — Nationwide EFH B

WorldWideView Rust data-source package for `arcgis.088db392a1e8.l0`.

ArcGIS FeatureServer layer 'Nationwide_EFH_B' from 'Essential Fish Habitat'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays Essential Fish Habitat in the United States. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=088db392a1e84e428388cac2b3af15da
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/nationwide_efh_1/FeatureServer
- Layer: `Nationwide_EFH_B` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

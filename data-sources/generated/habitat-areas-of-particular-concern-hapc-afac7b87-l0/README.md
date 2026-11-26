# Habitat Areas of Particular Concern — HAPC

WorldWideView Rust data-source package for `arcgis.afac7b877f5e.l0`.

ArcGIS FeatureServer layer 'HAPC' from 'Habitat Areas of Particular Concern'. The purpose of this dataset was to combine the individual HAPC feature classes from each region into one standardized and uniform dataset with proper metadata. A new set of attributes was created to store a common set of attributes with the most simplified information and provide linkages back to the original source documents. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=afac7b877f5e411a833597115376e23d
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/HAPC/FeatureServer
- Layer: `HAPC` (`esriGeometryPolygon`)
- Owner: `renee.eaton_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

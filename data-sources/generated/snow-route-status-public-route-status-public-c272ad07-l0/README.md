# Snow Route Status (public)

WorldWideView Rust data-source package for `arcgis.c272ad07bdeb.l0`.

ArcGIS FeatureServer layer 'Route_Status_Public' from 'Snow Route Status (public)'. Public road centerlines with the last serviced timestamp for use in the Active WInter Weather Event Dashboard map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c272ad07bdeb4cf2ac26f927da80f0ae
- Service: https://services3.arcgis.com/6Y56Ohy0RCFlntCT/arcgis/rest/services/Snow_Route_Status_(public)/FeatureServer
- Layer: `Route_Status_Public` (`esriGeometryPolyline`)
- Owner: `SnowOps1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Transit Stops Regional — Regional Transit Stops

WorldWideView Rust data-source package for `arcgis.39c1e0d1113d.l0`.

ArcGIS FeatureServer layer 'Regional Transit Stops' from 'Transit Stops Regional'. Sacramento regional transit stops. Transit stops that are within the SACOG Planning area and Tahoe Basin. This is a full collection of all transit stops including Bus, Light Rail and Amtrak. Data is obtained from the GTFS or (General Transit Feed Specification) from the transit operator.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=39c1e0d1113d47dda30ba8579b84e662
- Service: https://services.sacog.org/hosting/rest/services/Hosted/Transit_Stops_Regional/FeatureServer
- Layer: `Regional Transit Stops` (`esriGeometryPoint`)
- Owner: `SACOG_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

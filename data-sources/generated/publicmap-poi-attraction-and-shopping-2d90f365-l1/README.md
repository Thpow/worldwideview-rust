# PublicMap POI — Attraction and Shopping

WorldWideView Rust data-source package for `arcgis.2d90f365fa3a.l1`.

ArcGIS FeatureServer layer 'Attraction and Shopping' from 'PublicMap_POI'. Provides publicly accessible points of interest for the City of Waco, highlighting important community locations such as schools, hospitals, fire stations, attractions, shopping areas, and transportation facilities. Designed to support public map applications and community navigation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d90f365fa3a4156a26a009b8dfc7dea
- Service: https://gis.wacotx.gov/server/rest/services/PublicMap/PublicMap_Point_of_Interest/FeatureServer
- Layer: `Attraction and Shopping` (`esriGeometryPoint`)
- Owner: `brittanyk@wacotx.gov_WacoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

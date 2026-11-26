# SoCal Earth Ocean Acidification Monitoring Buoys — Mooring

WorldWideView Rust data-source package for `arcgis.47d3a01aabc3.l0`.

ArcGIS FeatureServer layer 'Mooring' from 'SoCal Earth Ocean Acidification Monitoring Buoys'. A map service of moored buoys participating in NOAA's Ocean Acidification Program (OAP). Attributes include links to detailed buoy descriptions and data access points. | Coastal resource dataset used for coastal resilience and marine ecosystem analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47d3a01aabc34885bdbe478a24ec79c9
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/OADS_Moorings/FeatureServer
- Layer: `Mooring` (`esriGeometryPoint`)
- Owner: `susanp@pitzer.edu_claremont`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

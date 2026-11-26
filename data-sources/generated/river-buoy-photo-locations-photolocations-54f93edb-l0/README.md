# River Buoy Photo Locations

WorldWideView Rust data-source package for `arcgis.54f93edbdc43.l0`.

ArcGIS FeatureServer layer 'PhotoLocations' from 'River Buoy Photo Locations'. This point feature layer represents the approximate location photos of the river buoys were taken.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=54f93edbdc43493aa2383369887fa601
- Service: https://services3.arcgis.com/Byd0XH4lLctQNFNt/arcgis/rest/services/River_Buoy_Photo_Locations/FeatureServer
- Layer: `PhotoLocations` (`esriGeometryPoint`)
- Owner: `njung_TNRD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

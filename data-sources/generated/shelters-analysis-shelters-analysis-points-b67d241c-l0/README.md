# shelters analysis — shelters analysis points

WorldWideView Rust data-source package for `arcgis.b67d241c8910.l0`.

ArcGIS FeatureServer layer 'shelters_analysis_points' from 'shelters_analysis'. This layer shows the official locations of temporary shelters identified for disaster response in the Dominican Republic. It is intended to support evacuation planning, coordination of humanitarian aid, and rapid decision-making during emergencies. Each shelter is geolocated and linked to local administrative units for integrated analysis with popu

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b67d241c89104161af5f864a93250750
- Service: https://services3.arcgis.com/t6lYS2Pmd8iVx1fy/arcgis/rest/services/shelters_analysis/FeatureServer
- Layer: `shelters_analysis_points` (`esriGeometryPoint`)
- Owner: `ernestino.fidalgo_unwfp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

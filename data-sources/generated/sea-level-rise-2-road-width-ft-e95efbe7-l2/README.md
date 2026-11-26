# Sea Level Rise 2 — Road Width (ft.)

WorldWideView Rust data-source package for `arcgis.e95efbe73c34.l2`.

ArcGIS FeatureServer layer 'Road Width (ft.)' from 'Sea Level Rise 2'. SJC Sea Level Rise projections using ESA Coastal Geo models for 2 yr and 5 yr probabilities. FEMA flood map is included for comparison. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e95efbe73c3443a980c26f23da8c028e
- Service: https://services.arcgis.com/PNkCg7xWnaf90qde/arcgis/rest/services/Sea_Level_Rise_2/FeatureServer
- Layer: `Road Width (ft.)` (`esriGeometryPolyline`)
- Owner: `susane_SJCGIS6`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# mpatt hu fisheries groundfish

WorldWideView Rust data-source package for `arcgis.2c2fbb0be0a1.l1`.

ArcGIS FeatureServer layer 'Red Sea Urchin Filtered Cells (<5 Unique Vessels) 2007-2015' from 'mpatt_hu_fisheries_groundfish'. These datasets show the general spatial distribution of commercial fishing harvest and landed values by fishery on a 1km x 1km planning grid.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c2fbb0be0a145a6bca4dec394b97c0c
- Service: https://services8.arcgis.com/ag0PQXb0mBxAuSZw/arcgis/rest/services/mpatt_hu_fisheries_groundfish/FeatureServer
- Layer: `Red Sea Urchin Filtered Cells (<5 Unique Vessels) 2007-2015` (`esriGeometryPolygon`)
- Owner: `seasketchuser1_mappocean`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

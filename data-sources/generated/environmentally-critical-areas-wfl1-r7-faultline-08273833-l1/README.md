# Environmentally Critical AREAS — R7 Faultline

WorldWideView Rust data-source package for `arcgis.08273833b911.l1`.

ArcGIS FeatureServer layer 'R7_Faultline' from 'ENVIRONMENTALLY CRITICAL AREAS_WFL1'. This map contains layers of different aspects of our environment that are considered to be environmentally critical area. These areas that are delineated as environmentally sensitive such that environmental impact are expected if certain type of proposed projects or programs are located, developed or implemented in it.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=08273833b9114e598e82add5b365a255
- Service: https://services6.arcgis.com/aMyh0Mk3gSqWvR3h/arcgis/rest/services/ENVIRONMENTALLY_CRITICAL_AREAS_WFL1/FeatureServer
- Layer: `R7_Faultline` (`esriGeometryPolyline`)
- Owner: `vepascobello`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

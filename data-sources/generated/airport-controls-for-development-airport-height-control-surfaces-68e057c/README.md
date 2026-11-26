# Airport Controls for Development — Airport Height Control Surfaces

WorldWideView Rust data-source package for `arcgis.68e057c539fa.l1`.

ArcGIS FeatureServer layer 'Airport Height Control Surfaces' from 'Airport Controls for Development'. Gisborne airport controls and restrictions as identified in the Tairawhiti Resource Management Plan. Includes, noise, height and control protection areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=68e057c539fa40eb8831055d8e391952
- Service: https://services7.arcgis.com/8G10QCd84QpdcTJ9/arcgis/rest/services/plan_airport_controls/FeatureServer
- Layer: `Airport Height Control Surfaces` (`esriGeometryPolyline`)
- Owner: `GisborneDistrictCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

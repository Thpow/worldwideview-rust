# Evacuations active public — Evacuation Routes

WorldWideView Rust data-source package for `arcgis.7068a59665b9.l1`.

ArcGIS FeatureServer layer 'Evacuation Routes' from 'Evacuations_active_public'. A public feature layer view used to view active evacuation routes, areas, and their status.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7068a59665b94c2bbb02696070cd3732
- Service: https://services6.arcgis.com/l7uujk4hHifqabRB/arcgis/rest/services/Evacuations_active_public/FeatureServer
- Layer: `Evacuation Routes` (`esriGeometryPolyline`)
- Owner: `dema.admin_AZDEMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

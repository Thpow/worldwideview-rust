# Monitoring Station view — Monitoring Station

WorldWideView Rust data-source package for `arcgis.65f150957e61.l0`.

ArcGIS FeatureServer layer 'Monitoring Station' from 'Monitoring Station view'. This layer shows the location of storm water monitoring stations within the City of Gold Coast

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65f150957e6146b28f887326a4bb382a
- Service: https://services-ap1.arcgis.com/lnVW0dLI3fvST2hd/arcgis/rest/services/Monitoring_Station_view/FeatureServer
- Layer: `Monitoring Station` (`esriGeometryPoint`)
- Owner: `CoGC_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

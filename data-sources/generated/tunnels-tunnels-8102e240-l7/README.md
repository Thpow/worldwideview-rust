# Tunnels

WorldWideView Rust data-source package for `arcgis.8102e2407d1a.l7`.

ArcGIS FeatureServer layer 'Tunnels' from 'Tunnels'. Collaboration layer view created for public viewing and displaying assets under the care and management of the Canal & River Trust.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8102e2407d1a4d4799a532a1a5b2238a
- Service: https://services.arcgis.com/DknzyjEEie5tEW0u/arcgis/rest/services/Tunnels_(Lines)/FeatureServer
- Layer: `Tunnels` (`esriGeometryPolyline`)
- Owner: `gis_bw`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

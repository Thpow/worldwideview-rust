# coastal countries USstates — coastlines

WorldWideView Rust data-source package for `arcgis.7635c7034892.l0`.

ArcGIS FeatureServer layer 'coastlines' from 'coastal countries USstates'. This feature service contains US states, countries and coastal lines of the world.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7635c703489246c186d17e688bfabfee
- Service: https://services5.arcgis.com/JNsV9gwtc6W7wYcK/arcgis/rest/services/coastal_countries_USstates/FeatureServer
- Layer: `coastlines` (`esriGeometryPolyline`)
- Owner: `rssemmens_kscgeog`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

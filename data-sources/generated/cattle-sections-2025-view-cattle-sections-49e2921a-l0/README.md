# cattle sections 2025 View — cattle sections

WorldWideView Rust data-source package for `arcgis.49e2921a2b30.l0`.

ArcGIS FeatureServer layer 'cattle_sections' from 'cattle_sections_2025 View'. This line layer is used to divide large cattle pastures into the dated sections as the animals move through the field, to guage timing of impact more accurately.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49e2921a2b3040eb99f889c3fed830b0
- Service: https://services5.arcgis.com/m2G1HX6mtf0Iwoos/arcgis/rest/services/cattle_sections/FeatureServer
- Layer: `cattle_sections` (`esriGeometryPolyline`)
- Owner: `marynj@stonebarnscenter.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

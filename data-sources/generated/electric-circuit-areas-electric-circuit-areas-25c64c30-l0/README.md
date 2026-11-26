# Electric Circuit Areas

WorldWideView Rust data-source package for `arcgis.25c64c305383.l0`.

ArcGIS FeatureServer layer 'Electric Circuit Areas' from 'Electric Circuit Areas'. To the best knowledge of City of Dublin OH, USA staff, these are the electric circuit areas in and around the City.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25c64c3053834271bf5366ac1b5ffd0e
- Service: https://services1.arcgis.com/NqY8dnPSEdMJhuRw/arcgis/rest/services/Electric_Circuit_Areas/FeatureServer
- Layer: `Electric Circuit Areas` (`esriGeometryPolygon`)
- Owner: `DublinOhio`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

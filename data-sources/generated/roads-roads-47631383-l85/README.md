# Roads (janell.weiss)

WorldWideView Rust data-source package for `arcgis.47631383fe09.l85`.

ArcGIS FeatureServer layer 'Roads' from 'Roads'. Mercer County, Ohio road centerlines

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47631383fe094f54872ea6b0817747f3
- Service: https://services5.arcgis.com/Hym5ktUHlHiJ3AfR/arcgis/rest/services/Roads/FeatureServer
- Layer: `Roads` (`esriGeometryPolyline`)
- Owner: `janell.weiss`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

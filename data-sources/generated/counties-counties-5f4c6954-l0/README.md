# Counties (SACOG Admin)

WorldWideView Rust data-source package for `arcgis.5f4c69541f6e.l0`.

ArcGIS FeatureServer layer 'Counties' from 'Counties'. This layer will no longer be updated New County Boundary layer as of July 2024 Six-county region with internal borders

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f4c69541f6e47fb9d0061208d2f4174
- Service: https://services6.arcgis.com/YBp5dUuxCMd8W1EI/arcgis/rest/services/Counties/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `SACOG_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# TX County View — TX County

WorldWideView Rust data-source package for `arcgis.67ba434eb0d2.l0`.

ArcGIS FeatureServer layer 'TX_County' from 'TX_County_View'. TX Counties view detailed outline along the TX border, owned by TAMFS EOC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67ba434eb0d24f898fbafb142a0012b2
- Service: https://services5.arcgis.com/ELI1iJkCzTIagHkp/arcgis/rest/services/TX_County_View/FeatureServer
- Layer: `TX_County` (`esriGeometryPolygon`)
- Owner: `eoc_tfsgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Wake Forest Zoning: Zoning

WorldWideView Rust data-source package for `arcgis.68140038aedf.l0`.

ArcGIS FeatureServer layer 'Zoning' from 'Wake Forest Zoning'. The Town of Wake Forest Zoning.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=68140038aedf459986cd8910a3ad9215
- Service: https://services1.arcgis.com/gqTCvanrwF2z2HEu/arcgis/rest/services/WFZoning/FeatureServer
- Layer: `Zoning` (`esriGeometryPolygon`)
- Owner: `twfgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

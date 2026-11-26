# NCCovid19 — NC Counties

WorldWideView Rust data-source package for `arcgis.969678bce431.l0`.

ArcGIS FeatureServer layer 'NC_Counties' from 'NCCovid19'. North Carolina COVID-10 Cases by County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=969678bce431494a8f64d7faade6e5b8
- Service: https://services.arcgis.com/iFBq2AW9XO0jYYF7/arcgis/rest/services/NCCovid19/FeatureServer
- Layer: `NC_Counties` (`esriGeometryPolygon`)
- Owner: `denright`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

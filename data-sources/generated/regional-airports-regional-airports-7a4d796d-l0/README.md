# regional airports

WorldWideView Rust data-source package for `arcgis.7a4d796dd6df.l0`.

ArcGIS FeatureServer layer 'regional_airports' from 'regional_airports'. The data set identifies regional general/commercial aviation facilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a4d796dd6df4646b365b670f40f7c59
- Service: https://services6.arcgis.com/GWxg6t7KXELn1thE/arcgis/rest/services/regional_airports/FeatureServer
- Layer: `regional_airports` (`esriGeometryPoint`)
- Owner: `kthomas_psrc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

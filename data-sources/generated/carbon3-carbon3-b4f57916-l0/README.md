# Carbon3

WorldWideView Rust data-source package for `arcgis.b4f5791654bb.l0`.

ArcGIS FeatureServer layer 'Carbon3' from 'Carbon3'. This shape feature provides the total amount of carbon and other greenhouse gases throughout various countries in the world.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4f5791654bb49e4ad5ff6e82a3af3b7
- Service: https://services3.arcgis.com/ucZrfBbFZZHIzPBO/arcgis/rest/services/Carbon3/FeatureServer
- Layer: `Carbon3` (`esriGeometryPolygon`)
- Owner: `vmonk1V`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

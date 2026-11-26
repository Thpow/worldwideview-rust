# CO Av Accidents 2016

WorldWideView Rust data-source package for `arcgis.0967acba9000.l0`.

ArcGIS FeatureServer layer 'Av Accidents 2016' from 'COAvAccidents_2016'. Avalanche deaths and other mountain information for Colorado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0967acba90004b358cf2fe12cb141c4f
- Service: https://services6.arcgis.com/GCnZOUuPzk5Nht4G/arcgis/rest/services/COAvAccidents_2016/FeatureServer
- Layer: `Av Accidents 2016` (`esriGeometryPoint`)
- Owner: `ddscott40`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

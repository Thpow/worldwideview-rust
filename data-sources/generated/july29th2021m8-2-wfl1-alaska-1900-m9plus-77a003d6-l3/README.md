# alaska 1900 M9plus

WorldWideView Rust data-source package for `arcgis.77a003d6471c.l3`.

ArcGIS FeatureServer layer 'alaska_1900_M9plus' from 'July29th2021M8_2_WFL1'. seismicity and rupture zone layers, for storymap

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77a003d6471c4c7c8014d4bc7a9eb095
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/July29th2021M8_2_WFL1/FeatureServer
- Layer: `alaska_1900_M9plus` (`esriGeometryPoint`)
- Owner: `esjones@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

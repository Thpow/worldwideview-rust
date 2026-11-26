# 01 The Great Miami Hurricane 1926 — Hurricane Points

WorldWideView Rust data-source package for `arcgis.58745b9d8fae.l0`.

ArcGIS FeatureServer layer 'Hurricane Points' from '01_TheGreatMiamiHurricane_1926'. The Great Miami hurricane struck Miami on September 18th of 1926, destroying the city. Under contemporary levels of population and development, this storm has been rated the worste storm of all time.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58745b9d8fae466baf46713c94d8061c
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/01_TheGreatMiamiHurricane_1926/FeatureServer
- Layer: `Hurricane Points` (`esriGeometryPoint`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# 02 Hurricane Katrina 2005 — Hurricane Points

WorldWideView Rust data-source package for `arcgis.d179e85fe04c.l0`.

ArcGIS FeatureServer layer 'Hurricane Points' from '02_HurricaneKatrina_2005'. Hurricane Katrina is ranked as the 2nd most damaging storms when normalized.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d179e85fe04c47faaec0eaa9437f1156
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/02_HurricaneKatrina_2005/FeatureServer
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

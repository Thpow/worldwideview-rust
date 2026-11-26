# 05 Hurricane Andrew 1992 — Hurricane Points

WorldWideView Rust data-source package for `arcgis.f4d67246cdf8.l0`.

ArcGIS FeatureServer layer 'Hurricane Points' from '05_HurricaneAndrew_1992'. Hurricane Andrew is ranked as the 5th most damaging storm since 1900, when data is normalized to today.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f4d67246cdf84ccba63fd1225713b591
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/05_HurricaneAndrew_1992/FeatureServer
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

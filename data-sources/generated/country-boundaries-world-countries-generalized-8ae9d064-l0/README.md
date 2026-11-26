# Country Boundaries — World Countries Generalized

WorldWideView Rust data-source package for `arcgis.8ae9d064d705.l0`.

ArcGIS FeatureServer layer 'World_Countries_Generalized' from 'Country Boundaries'. World Countries Generalized represents generalized boundaries for the countries of the world. It has been drawn in white.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ae9d064d705454392a7c5af4b2b420a
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_Countries_(Generalized)/FeatureServer
- Layer: `World_Countries_Generalized` (`esriGeometryPolygon`)
- Owner: `Vivek.Goel_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Cpwhph Terrestrial Data — Bald Eagle Active Nest Site HPHC

WorldWideView Rust data-source package for `arcgis.89680b8ea64b.l0`.

ArcGIS FeatureServer layer 'Bald Eagle Active Nest Site HPHC' from 'CPWHPHTerrestrialData'. CPW High Priority Habitat (HPH) data. This data was compiled for the Colorado Energy & Carbon Management Commission in response to SB181. These layers may contain interim updates by CPW and may not represent features approved by the Commission.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=89680b8ea64b4aa090e8fb904528674b
- Service: https://services5.arcgis.com/ttNGmDvKQA7oeDQ3/arcgis/rest/services/CPWHPHTerrestrialData/FeatureServer
- Layer: `Bald Eagle Active Nest Site HPHC` (`esriGeometryPolygon`)
- Owner: `rsaccoCPW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

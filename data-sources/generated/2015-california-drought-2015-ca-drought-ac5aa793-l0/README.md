# 2015 California Drought — 2015 CA Drought

WorldWideView Rust data-source package for `arcgis.ac5aa793b111.l0`.

ArcGIS FeatureServer layer '2015_CA_Drought' from '2015_California_Drought'. California Drought Conditions on October 6th, 2015

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac5aa793b11146ce95a0696586d3c323
- Service: https://services1.arcgis.com/ZGrptGlLV2IILABw/arcgis/rest/services/2015_California_Drought/FeatureServer
- Layer: `2015_CA_Drought` (`esriGeometryPolygon`)
- Owner: `InternationalPrograms_DirectRelief`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

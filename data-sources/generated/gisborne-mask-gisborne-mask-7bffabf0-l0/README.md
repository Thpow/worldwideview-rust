# Gisborne Mask

WorldWideView Rust data-source package for `arcgis.7bffabf0ca90.l0`.

ArcGIS FeatureServer layer 'Gisborne Mask' from 'Gisborne Mask'. World mask highlighting Gisborne Region. Primarily for use in Tairawhiti Tsunami Maps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7bffabf0ca90459eaf6115be15cc815c
- Service: https://services7.arcgis.com/8G10QCd84QpdcTJ9/arcgis/rest/services/TsunamiGisborne_Mask/FeatureServer
- Layer: `Gisborne Mask` (`esriGeometryPolygon`)
- Owner: `GisborneDistrictCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

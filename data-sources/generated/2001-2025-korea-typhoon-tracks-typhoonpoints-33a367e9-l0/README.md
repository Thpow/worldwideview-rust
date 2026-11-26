# Typhoon Points

WorldWideView Rust data-source package for `arcgis.33a367e912f6.l0`.

ArcGIS FeatureServer layer 'TyphoonPoints' from '과거태풍정보(2001년-2025년) / Korea Typhoon Tracks'. 기상청에서 제공하는 과거태풍 위치 정보를 ArcGIS Pro에서 선으로 연결하여 만든 태풍 경로입니다. This is a typhoon track created in ArcGIS Pro by connecting past typhoon location points provided by the Korea Meteorological Administration(KMA).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33a367e912f643ceac510a5539023a39
- Service: https://portal.esrikr.com/arcgis/rest/services/Hosted/Typhoon_2001_2024_final2/FeatureServer
- Layer: `TyphoonPoints` (`esriGeometryPoint`)
- Owner: `Esri_KR_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

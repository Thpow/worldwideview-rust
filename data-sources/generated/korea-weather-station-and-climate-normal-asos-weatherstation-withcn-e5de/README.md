# 날씨관측지점정보 및 기후평년값/ Korea Weather Station and Climate Normal — ASOS Weather Station withCN

WorldWideView Rust data-source package for `arcgis.e5de660f44f3.l8`.

ArcGIS FeatureServer layer 'ASOS_WeatherStation_withCN' from '날씨관측지점정보 및 기후평년값/ Korea Weather Station and Climate Normal'. 기상청에서 제공하는 날씨 관측 지점 공간정보와 각 지점의 기후 평년값(1991-2020년 평균값)입니다 / Korea Weather Station Information and its Climate Normal provided by Korea Meteorological Administration.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5de660f44f340d79765a4590fe9ed3f
- Service: https://portal.esrikr.com/arcgis/rest/services/Hosted/WeatherStation_ClimateNormal/FeatureServer
- Layer: `ASOS_WeatherStation_withCN` (`esriGeometryPoint`)
- Owner: `Esri_KR_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

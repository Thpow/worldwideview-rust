# Climate Lesson 1.1

WorldWideView Rust data-source package for `arcgis.0b1572d9096a.l0`.

ArcGIS FeatureServer layer 'MichiganStationswAvgs19912020_WithinIncoproatedArea_UpdatedName' from 'Climate Lesson 1.1: Michigan Weather Stations (Averages 1991-2020) and Incorporated Areas'. This feature service is used to display monthly station temperature and precipitation averages between 1991 - 2020. The data used in this service was derived from the National Centers for Environmental Information at NOAA (https://www.ncei.noaa.gov/).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b1572d9096a433989a9ad4e83767357
- Service: https://services1.arcgis.com/FNjlrOFR0aGJ71Tg/arcgis/rest/services/MichiganStationswAvgs19912020_WithinIncoproatedArea_UpdatedName/FeatureServer
- Layer: `MichiganStationswAvgs19912020_WithinIncoproatedArea_UpdatedName` (`esriGeometryPoint`)
- Owner: `EgleAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

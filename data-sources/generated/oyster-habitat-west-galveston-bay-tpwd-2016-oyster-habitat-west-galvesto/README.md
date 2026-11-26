# Oyster Habitat — West Galveston Bay 2016

WorldWideView Rust data-source package for `arcgis.44c6ce5db00d.l0`.

ArcGIS FeatureServer layer 'Oyster Habitat: West Galveston Bay 2016' from 'Oyster Habitat: West Galveston Bay TPWD 2016'. Oyster habitat was delineated from sidescan sonar surveys in West Galveston Bay. Surveys were conducted by TPWD field staff from 2014-2016.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44c6ce5db00d4fdf8a70b5c4a48422f5
- Service: https://services1.arcgis.com/1mtXwieMId59thmg/arcgis/rest/services/WestGalvestonBay_OysterHabitatMap_TPWD2016_shp/FeatureServer
- Layer: `Oyster Habitat: West Galveston Bay 2016` (`esriGeometryPolygon`)
- Owner: `TPWD_CoastalFisheries`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

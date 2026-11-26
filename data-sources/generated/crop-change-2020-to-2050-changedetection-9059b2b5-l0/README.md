# Change Detection

WorldWideView Rust data-source package for `arcgis.9059b2b5856e.l0`.

ArcGIS FeatureServer layer 'ChangeDetection' from 'Crop Change 2020 to 2050'. Change in land cover from crops between 2020 and 2050

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9059b2b5856e43e3be349a252125d6f7
- Service: https://services1.arcgis.com/zu8dBGfmKCvrZHh2/arcgis/rest/services/Crop_Change_2020_to_2050/FeatureServer
- Layer: `ChangeDetection` (`esriGeometryPolygon`)
- Owner: `pokeyo_esridubaioffice`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

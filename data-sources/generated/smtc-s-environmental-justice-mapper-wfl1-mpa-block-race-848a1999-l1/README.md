# SMTC s Environmental Justice Mapper — MPA Block Race

WorldWideView Rust data-source package for `arcgis.848a1999932f.l1`.

ArcGIS FeatureServer layer 'MPA_Block_Race' from 'SMTC_s Environmental Justice Mapper_WFL1'. This map contains selected demographic indices for the SMTC MPA. Sources include the US 2020 Decennial Census and the 2015-2019 and 2014-2018 American Community Survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=848a1999932f4280861a59222af81383
- Service: https://services.arcgis.com/VKsXnNFZWqZPADvR/arcgis/rest/services/SMTC_s_Environmental_Justice_Mapper_WFL1/FeatureServer
- Layer: `MPA_Block_Race` (`esriGeometryPolygon`)
- Owner: `SMTC_MPO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

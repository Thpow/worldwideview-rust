# Oyster Habitat

WorldWideView Rust data-source package for `arcgis.f5abe3ea67e1.l0`.

ArcGIS FeatureServer layer 'Oyster Habitat: Galveston Bay 2008-2016' from 'Oyster Habitat: Galveston Bay TPWD 2008-2016'. Oyster habitat delineated from sidescan survey completed by TPWD from 2008-2016.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f5abe3ea67e14500a94e79141cddc8d9
- Service: https://services1.arcgis.com/1mtXwieMId59thmg/arcgis/rest/services/GalvestonBay_TPWDOysterHabitat_2008_2016/FeatureServer
- Layer: `Oyster Habitat: Galveston Bay 2008-2016` (`esriGeometryPolygon`)
- Owner: `TPWD_CoastalFisheries`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

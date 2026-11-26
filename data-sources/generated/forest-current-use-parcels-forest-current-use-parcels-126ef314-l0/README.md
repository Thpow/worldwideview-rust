# Forest Current Use Parcels: Forest Current Use Parcels

WorldWideView Rust data-source package for `arcgis.126ef3148b6d.l0`.

ArcGIS FeatureServer layer 'Forest Current Use Parcels' from 'Forest Current Use Parcels'. Parcels receiving a tax incentive for maintining use of property for the growth and harvest of timber for commercial purposes. The majority of parcels have the entire area enrolled but this also includes parcels with areas excluded.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=126ef3148b6d4b81b60512acefe33c10
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/CUT_FOREST_AREA_1982/FeatureServer
- Layer: `Forest Current Use Parcels` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

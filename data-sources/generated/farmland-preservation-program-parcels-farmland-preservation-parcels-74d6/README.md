# Farmland Preservation Program Parcels — Farmland Preservation Parcels

WorldWideView Rust data-source package for `arcgis.74d6ff7ad8a0.l0`.

ArcGIS FeatureServer layer 'Farmland Preservation Parcels' from 'Farmland Preservation Program Parcels'. Contains individual parcels within the Farmland Preservation Program for which the development rights have been sold and the property is restricted to agricultural use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=74d6ff7ad8a048ccbcf15bfc3664d311
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/FPP_PARCEL_AREA_2862/FeatureServer
- Layer: `Farmland Preservation Parcels` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

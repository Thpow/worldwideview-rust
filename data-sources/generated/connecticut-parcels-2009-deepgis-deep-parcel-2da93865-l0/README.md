# Connecticut Parcels 2009 — deepgis.DEEP.Parcel

WorldWideView Rust data-source package for `arcgis.2da93865e58c.l0`.

ArcGIS FeatureServer layer 'deepgis.DEEP.PARCEL' from 'Connecticut Parcels 2009'. This 2009 parcel layer is used by the Department of Energy and Environmental Protection, Division of Land Acquisition and Management as a data source for creating a statewide layer of permanently protected open space for the Protected Open Space Mapping. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2da93865e58c44b9aed7fd95bf100b32
- Service: https://services1.arcgis.com/FjPcSmEFuDYlIdKC/arcgis/rest/services/Connecticut_Parcels_for_Protected_Open_Space_Mapping/FeatureServer
- Layer: `deepgis.DEEP.PARCEL` (`esriGeometryPolygon`)
- Owner: `deepgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

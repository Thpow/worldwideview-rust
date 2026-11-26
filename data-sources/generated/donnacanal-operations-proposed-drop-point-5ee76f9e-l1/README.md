# DonnaCanal Operations — Proposed Drop Point

WorldWideView Rust data-source package for `arcgis.5ee76f9ec8a2.l1`.

ArcGIS FeatureServer layer 'Proposed Drop Point' from 'DonnaCanal_Operations'. The Donna Canal and Reservoir System is a 400-acre area located southwest of the City of Donna, Texas in southeast Hidalgo County within the Arroyo Colorado watershed. The water from the system is used by the City of Donna as a drinking water supply and for crop irrigation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ee76f9ec8a2458daacbe090c810aaf0
- Service: https://utility.arcgis.com/usrsvcs/servers/5ee76f9ec8a2458daacbe090c810aaf0/rest/services/R6DonnaCanal/DonnaCanal_Operations/FeatureServer
- Layer: `Proposed Drop Point` (`esriGeometryPoint`)
- Owner: `David.Cook_EPAEXT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

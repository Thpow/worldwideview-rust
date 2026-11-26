# Hazardous Waste — Hazardous Waste TSD

WorldWideView Rust data-source package for `arcgis.5c9f44b88c0a.l0`.

ArcGIS FeatureServer layer 'Hazardous Waste TSD' from 'Hazardous Waste'. The intention with which the data set was developed is for general reference only. It is representative only presenting a single point in time for hazardous waste - trasnsport, storage, and disposal locations. It is not the final or authoritative legal documentation for hazardous waste - trasnsport, storage, and disposal locations in Arizona.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c9f44b88c0a452b80bd49dfaf8e6251
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/Hazardous_Waste/FeatureServer
- Layer: `Hazardous Waste TSD` (`esriGeometryPoint`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

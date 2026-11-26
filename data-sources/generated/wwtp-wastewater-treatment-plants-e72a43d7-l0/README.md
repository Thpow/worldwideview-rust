# WWTP — Wastewater - Treatment Plants

WorldWideView Rust data-source package for `arcgis.e72a43d7a15f.l0`.

ArcGIS FeatureServer layer 'Wastewater - Treatment Plants' from 'WWTP'. This data set is for general reference purposes only. It presents only a single point in time for Wastewater Treatment Plant locations. It is not the final or authoritative legal documentation for Wastewater Treatment Plant locations or wastewater permitted facilites located in Arizona.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e72a43d7a15f4819933cfa74510c77da
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/WWTP/FeatureServer
- Layer: `Wastewater - Treatment Plants` (`esriGeometryPoint`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

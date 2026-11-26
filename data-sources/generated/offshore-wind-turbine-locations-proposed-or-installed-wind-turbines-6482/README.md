# Offshore Wind - Turbine Locations (Proposed or Installed) — Wind Turbines

WorldWideView Rust data-source package for `arcgis.648285d6325b.l0`.

ArcGIS FeatureServer layer 'Wind Turbines' from 'Offshore Wind - Turbine Locations (Proposed or Installed)'. Proposed or final locations of Wind Turbines within a Wind Farm project. Until installed, all locations and turbine particulars are subject to change.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=648285d6325b427fb12828762c542911
- Service: https://services7.arcgis.com/G5Ma95RzqJRPKsWL/arcgis/rest/services/Offshore_Wind_-_Proposed_or_Installed_Turbine_Locations/FeatureServer
- Layer: `Wind Turbines` (`esriGeometryPoint`)
- Owner: `BOEM_GeoSEAS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

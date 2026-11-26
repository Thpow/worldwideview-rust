# CNMI Broadband Features and Infrastructure — Community Anchor Institutions

WorldWideView Rust data-source package for `arcgis.1a57a7fbc016.l1`.

ArcGIS FeatureServer layer 'Community Anchor Institutions' from 'CNMI Broadband Features and Infrastructure'. Grouping of broadband features and infrastructure, current as of September 2025. Features include Broadband Serviceable Locations (and service status), community anchor institutions, and census tract data used for summarizing serviceable areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1a57a7fbc0164d0285d1d161fc78ef2c
- Service: https://services3.arcgis.com/4Zeh5m68zOX6235S/arcgis/rest/services/CNMI_Broadband_Features_and_Infrastructure/FeatureServer
- Layer: `Community Anchor Institutions` (`esriGeometryPoint`)
- Owner: `PCRP_geospatial`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

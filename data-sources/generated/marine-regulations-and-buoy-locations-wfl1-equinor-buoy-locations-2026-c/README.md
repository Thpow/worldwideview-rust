# Marine Regulations and Buoy Locations — Equinor Buoy Locations 2026

WorldWideView Rust data-source package for `arcgis.c42b98818703.l0`.

ArcGIS FeatureServer layer 'Equinor_Buoy_Locations_2026' from 'Marine Regulations and Buoy Locations_WFL1'. Web map displaying marine navigation regulations and buoy locations along the U.S. East Coast. The map includes shipping traffic lanes, separation zones, shipping safety fairways, mandatory ship reporting areas for the protection of North Atlantic right whales, and buoy locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c42b9881870343b5bb7ef109c31ca03f
- Service: https://services.arcgis.com/x494PplYsmeeZsYB/arcgis/rest/services/Marine_Regulations_and_Buoy_Locations_WFL1/FeatureServer
- Layer: `Equinor_Buoy_Locations_2026` (`esriGeometryPoint`)
- Owner: `wacahuana_WCS_Global`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

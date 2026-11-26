# Alachua County Critical Infrastructure — Airports Private Alachua

WorldWideView Rust data-source package for `arcgis.6037b57bfc51.l0`.

ArcGIS FeatureServer layer 'Airports_Private_Alachua' from 'Alachua County Critical Infrastructure_WFL1'. Web map identifying areas of critical infrastructure for Alachua County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6037b57bfc51445c921c9719e7135a1d
- Service: https://services1.arcgis.com/pdgME6WNwHQeBFHS/arcgis/rest/services/Alachua_County_Critical_Infrastructure_WFL1/FeatureServer
- Layer: `Airports_Private_Alachua` (`esriGeometryPoint`)
- Owner: `abuchans_jonesedmunds`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

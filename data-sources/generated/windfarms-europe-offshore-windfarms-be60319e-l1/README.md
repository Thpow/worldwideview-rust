# Windfarms - Europe — Offshore Windfarms

WorldWideView Rust data-source package for `arcgis.be60319e9aa2.l1`.

ArcGIS FeatureServer layer 'Offshore Windfarms' from 'Windfarms - Europe'. The map shows locations of offshore windfarms in the EU. Data from the european marine observation and data network (EMOD): https://www.emodnet-humanactivities.eu/search-results.php?dataname=Wind+Farms+%28Polygons%29

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be60319e9aa24953896cc98c56ba06d0
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/EU_Windfarms/FeatureServer
- Layer: `Offshore Windfarms` (`esriGeometryPoint`)
- Owner: `Ferrar@FracTracker.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

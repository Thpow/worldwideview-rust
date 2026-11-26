# New Jersey Aviation Facilities — Helistops

WorldWideView Rust data-source package for `arcgis.2a7b30a81822.l6`.

ArcGIS FeatureServer layer 'Helistops' from 'New Jersey Aviation Facilities'. This features shows NJ Airports, Heliports and Helistops features. A Helistop is a landing area for helicopters that isn't dedicated solely to that purpose. Helistops can be in multiple use areas like parking lots, dock areas, parks, athletic fields or other suitable open areas. A heliport is a dedicated helicopter landing pad used solely for helic

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a7b30a8182244749e789c7fe4c4670b
- Service: https://services.arcgis.com/HggmsDF7UJsNN1FK/arcgis/rest/services/New_Jersey_Aviation_Facilities_26/FeatureServer
- Layer: `Helistops` (`esriGeometryPoint`)
- Owner: `NJDOTGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

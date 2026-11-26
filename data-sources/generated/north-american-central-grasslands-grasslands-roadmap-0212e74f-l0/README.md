# North American Central Grasslands — Grasslands Roadmap

WorldWideView Rust data-source package for `arcgis.0212e74fc63e.l0`.

ArcGIS FeatureServer layer 'Grasslands Roadmap' from 'North American Central Grasslands'. The Central Grasslands Roadmap was determined by a sub-committee of the CGR metrics group including experts on birds, other wildlife, and landscapes. It is based on three datasets: the Commission for Environmental Cooperation (CEC) Great Plains ecoregion boundary, grassland Migratory Bird Joint Ventures, and grassland Partners in Flight Bird Conser

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0212e74fc63e4aa989a71b0f6c2dcb1b
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/North_American_Central_Grasslands/FeatureServer
- Layer: `Grasslands Roadmap` (`esriGeometryPolygon`)
- Owner: `matthew_heller@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# NGO Repair Database — Explosion Site

WorldWideView Rust data-source package for `arcgis.98b413a38b4b.l24`.

ArcGIS FeatureServer layer 'Explosion Site' from 'NGO Repair Database v2_WFL1'. The response to the Beirut Port Explosion in Beirut’s residential quarters was largely led by non-governmental organizations (NGOs). These organizations intervened without a comprehensive or integrated approach, each articulating a strategy for approaching shelter repair in accordance to internal criteria and/or parameters dictated by their donors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=98b413a38b4b4d5380ead2f4d09d42eb
- Service: https://services3.arcgis.com/tuNLpt6Wfhd22qmO/arcgis/rest/services/NGO_Repair_Database_v2_WFL1/FeatureServer
- Layer: `Explosion Site` (`esriGeometryPolygon`)
- Owner: `hb98_AUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

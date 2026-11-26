# Beredskapsmal — Hendelse Punkt

WorldWideView Rust data-source package for `arcgis.ad8e40d4f12a.l1`.

ArcGIS FeatureServer layer 'HendelsePunkt' from 'Beredskapsmal'. Kartet viser beredskapsmal ihht mal fra Politi, helse, brann (DSB), Kartverket anno 2003

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad8e40d4f12a4d57b3bf2ce9c03deab0
- Service: https://services.arcgis.com/PdUYt91ohJfR04kk/arcgis/rest/services/Beredskapsmal/FeatureServer
- Layer: `HendelsePunkt` (`esriGeometryPoint`)
- Owner: `KommuneTore`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

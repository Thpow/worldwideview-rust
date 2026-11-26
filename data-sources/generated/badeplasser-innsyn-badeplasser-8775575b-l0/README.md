# Badeplasser Innsyn — Badeplasser

WorldWideView Rust data-source package for `arcgis.8775575b2647.l0`.

ArcGIS FeatureServer layer 'Badeplasser' from 'Badeplasser INNSYN'. Innsynstjeneste som inneholder badeplasser med badevannstemperatur i Halden kommune

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8775575b26474c2eb721d01e89d8f138
- Service: https://services5.arcgis.com/11d3pK26AR5cueFZ/arcgis/rest/services/Badeplasser_INNSYN/FeatureServer
- Layer: `Badeplasser` (`esriGeometryPoint`)
- Owner: `Halden_Anne`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
